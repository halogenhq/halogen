package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"math"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Each of nil when the list summarizes no column that the user sees.
type summarizing interface {
	// Of the records that listing shows, nil too when they are all that match.
	pageSummaries(ctx context.Context, query schema.TableQuery, listing recordList) (schema.ColumnSummaries, error)
	// Of every record that query's search, filters and tab match.
	allSummaries(ctx context.Context, query schema.TableQuery) (schema.ColumnSummaries, error)
}

func summarizes(table schema.Table) bool {
	return slices.ContainsFunc(table.Columns, func(column schema.Column) bool { return column.Props["summarizers"] != nil })
}

func nullableSummaries(summaries schema.ColumnSummaries, err error) (schema.Nullable[schema.ColumnSummaries], error) {
	if summaries == nil {
		return schema.Null[schema.ColumnSummaries](), err
	}

	return schema.NewNullable(summaries), err
}

func (r *Resource[M, U]) pageSummaries(ctx context.Context, query schema.TableQuery, listing recordList) (schema.ColumnSummaries, error) {
	if !isPaged(listing.Records) {
		return nil, nil
	}
	table, err := r.tableFor(ctx)
	if err != nil || len(table.list.Summaries) == 0 {
		return nil, err
	}
	list := table.list
	matching, err := r.summaryRows(ctx, list, query)
	if err != nil {
		return nil, err
	}
	keys := make([]any, len(listing.Rows))
	for i, row := range listing.Rows {
		if keys[i], err = r.recordKeyOf(row); err != nil {
			return nil, err
		}
	}
	names := slices.Sorted(maps.Keys(list.Summaries))

	return summarize(ctx, matching.WhereIn(r.keyColumn, keys).Reorder().Select(names...), list.Summaries)
}

func (r *Resource[M, U]) allSummaries(ctx context.Context, query schema.TableQuery) (schema.ColumnSummaries, error) {
	table, err := r.tableFor(ctx)
	if err != nil || len(table.list.Summaries) == 0 {
		return nil, err
	}
	list := table.list
	matching, err := r.summaryRows(ctx, list, query)
	if err != nil {
		return nil, err
	}
	names := slices.Sorted(maps.Keys(list.Summaries))

	return summarize(ctx, matching.Reorder().Select(names...), list.Summaries)
}

func (r *Resource[M, U]) summaryRows(ctx context.Context, list *bind.Table, query schema.TableQuery) (*model.Builder[M], error) {
	matched, _, err := bind.Searches(ctx, r.trashScope(ctx, query), list, query)
	if err != nil {
		return nil, err
	}
	return bind.Narrow(ctx, matched, list, query)
}

func (r *Resource[M, U]) summarizeGroups(ctx context.Context, list *bind.Table, query schema.TableQuery, column string, rows []any, groups []schema.RecordGroup) error {
	matching, err := r.summaryRows(ctx, list, query)
	if err != nil {
		return err
	}
	names := slices.Sorted(maps.Keys(list.Summaries))
	if !slices.Contains(names, column) {
		names = append(names, column)
	}
	grouped := groupedRows{
		rows:      matching.Reorder().Select(names...),
		blank:     matching.WhereNull(column).Reorder().Select(names...),
		column:    column,
		samples:   db.Table(bind.TableOf(reflect.TypeFor[M]())).Select(r.keyColumn+" as "+groupKey, column+" as "+groupValue),
		keyColumn: r.keyColumn,
		keys:      make([]any, len(groups)),
	}
	for i, group := range groups {
		if grouped.keys[i], err = r.recordKeyOf(rows[group.Start]); err != nil {
			return err
		}
	}

	return grouped.summarize(ctx, list.Summaries, groups)
}

// A list that scrolls on has no page to summarize apart from all its records.
func isPaged(records schema.Records) bool {
	switch {
	case records.Paginator != nil:
		return records.Paginator.PrevPageURL != nil || records.Paginator.NextPageURL != nil
	case records.Simple != nil:
		return records.Simple.PrevPageURL != nil || records.Simple.NextPageURL != nil
	}

	return false
}

const (
	rowsAlias   = "halogen_rows"
	groupsAlias = "halogen_groups"
	groupKey    = "halogen_group_key"
	groupValue  = "halogen_group_value"
)

// In one query, over rows that hold the summarized columns.
func summarize(ctx context.Context, rows *db.Query, summaries map[string][]bind.Summary) (schema.ColumnSummaries, error) {
	totals := newTotals(db.From(ctx).Dialect(), summaries)
	row := reflect.New(reflect.StructOf(totals.fields)).Elem()
	err := db.TableSub(rows, rowsAlias).SelectRaw(strings.Join(totals.selections, ", ")).FirstInto(ctx, row.Addr().Interface())
	if err != nil {
		return nil, err
	}

	return totals.read(row)
}

// The records that a list matches, with the column they group by. The page's
// groups join them by the value that a record of each holds in the database,
// so that the engine compares the values as it groups them and none is read
// here to tell the groups apart.
type groupedRows struct {
	// The records that have a value, or may, and those without one.
	rows, blank *db.Query
	// The column of rows that holds the value.
	column string
	// The key and the value of the records of the list's table.
	samples   *db.Query
	keyColumn string
	// The key of a record of each of the page's groups.
	keys []any
}

// In one query, the summaries of each of groups.
func (g groupedRows) summarize(ctx context.Context, summaries map[string][]bind.Summary, groups []schema.RecordGroup) error {
	var blank, valued []any
	for i, group := range groups {
		if group.Key == nil {
			blank = append(blank, g.keys[i])
		} else {
			valued = append(valued, g.keys[i])
		}
	}
	totals := newTotals(db.From(ctx).Dialect(), summaries)
	selected := func(joined *db.Query) *db.Query {
		return joined.Select(groupsAlias + "." + groupKey).SelectRaw(strings.Join(totals.selections, ", ")).GroupBy(groupsAlias + "." + groupKey)
	}
	ofValues := selected(db.TableSub(g.rows, rowsAlias).
		JoinSub(g.samples.WhereIn(g.keyColumn, valued), groupsAlias, groupsAlias+"."+groupValue, "=", rowsAlias+"."+g.column))
	ofNone := selected(db.TableSub(g.blank, rowsAlias).
		JoinSubOn(g.samples.WhereIn(g.keyColumn, blank), groupsAlias, func(q *db.Query) *db.Query {
			return q.WhereNull(groupsAlias + "." + groupValue)
		}))
	query := ofValues
	switch {
	case len(valued) == 0:
		query = ofNone
	case len(blank) > 0:
		query = ofValues.UnionAll(ofNone)
	}
	key := reflect.StructField{Name: "Key", Type: reflect.TypeOf(g.keys[0]), Tag: reflect.StructTag(`db:"` + groupKey + `"`)}
	read := reflect.New(reflect.SliceOf(reflect.StructOf(append(totals.fields, key))))
	if err := query.GetInto(ctx, read.Interface()); err != nil {
		return err
	}
	for _, row := range read.Elem().Seq2() {
		i := slices.Index(g.keys, row.FieldByName("Key").Interface())
		if i < 0 {
			continue
		}
		values, err := totals.read(row)
		if err != nil {
			return err
		}
		groups[i].Summaries = make(map[string]jsontext.Value, len(values))
		for name, summary := range values {
			if groups[i].Summaries[name], err = json.Marshal(summary); err != nil {
				return err
			}
		}
	}

	return nil
}

// What a query selects for a list's summaries, and the fields of a row of it
// in the same order.
type totals struct {
	names      []string
	summaries  map[string][]bind.Summary
	selections []string
	fields     []reflect.StructField
}

func newTotals(dialect db.Dialect, summaries map[string][]bind.Summary) totals {
	t := totals{names: slices.Sorted(maps.Keys(summaries)), summaries: summaries}
	for index, name := range t.names {
		value := dialect.Quote(rowsAlias + "." + name)
		for _, summary := range summaries[name] {
			alias := fmt.Sprintf("summary_%d_%s", index, summary.Kind)
			switch summary.Kind {
			case schema.SummaryKindCount:
				t.add("count("+value+")", alias, reflect.TypeFor[*int64]())
			case schema.SummaryKindSum:
				t.add("sum("+value+")", alias, reflect.TypeFor[*string]())
			case schema.SummaryKindAverage:
				operand := value
				// MySQL and MariaDB round integer AVG to four decimal places by default.
				if summary.Integer && (dialect == db.MySQL || dialect == db.MariaDB) {
					operand = "cast(" + value + " as double)"
				}
				t.add("avg("+operand+")", alias, reflect.TypeFor[*string]())
			case schema.SummaryKindRange:
				t.add("min("+value+")", alias+"_min", reflect.PointerTo(summary.Type))
				t.add("max("+value+")", alias+"_max", reflect.PointerTo(summary.Type))
			}
		}
	}

	return t
}

func (t *totals) add(sql, alias string, value reflect.Type) {
	t.selections = append(t.selections, sql+" as "+alias)
	t.fields = append(t.fields, reflect.StructField{Name: fmt.Sprintf("F%d", len(t.fields)), Type: value, Tag: reflect.StructTag(`db:"` + alias + `"`)})
}

func (t totals) read(row reflect.Value) (schema.ColumnSummaries, error) {
	values := schema.ColumnSummaries{}
	field := 0
	next := func() reflect.Value {
		field++
		return row.Field(field - 1)
	}
	for _, name := range t.names {
		column := schema.ColumnSummary{}
		for _, summary := range t.summaries[name] {
			switch summary.Kind {
			case schema.SummaryKindCount:
				column.Count = new(int64(0))
				if counted := next(); !counted.IsNil() {
					*column.Count = counted.Elem().Int()
				}
			case schema.SummaryKindSum:
				// SQL's sum of no rows is null, where the list's is 0.
				sum, err := number(next(), summary.Integer)
				if err != nil {
					return nil, err
				}
				if sum == nil {
					sum = jsontext.Value("0")
				}
				column.Sum = schema.NewNullable(sum)
			case schema.SummaryKindAverage:
				average, err := number(next(), false)
				if err != nil {
					return nil, err
				}
				column.Average = schema.Null[jsontext.Value]()
				if average != nil {
					column.Average = schema.NewNullable(average)
				}
			case schema.SummaryKindRange:
				min, err := json.Marshal(next().Interface())
				if err != nil {
					return nil, err
				}
				max, err := json.Marshal(next().Interface())
				if err != nil {
					return nil, err
				}
				column.Range = &schema.SummaryRange{Min: min, Max: max}
			}
		}
		values[name] = column
	}

	return values, nil
}

// An integer past what a JavaScript number holds travels as its text.
func number(value reflect.Value, integer bool) (jsontext.Value, error) {
	if value.IsNil() {
		return nil, nil
	}
	text := value.Elem().String()
	if integer {
		whole, err := strconv.ParseInt(text, 10, 64)
		if errors.Is(err, strconv.ErrRange) {
			return json.Marshal(text)
		}
		if err != nil {
			return nil, fmt.Errorf("halogen: a sum of whole numbers reads as %q: %w", text, err)
		}
		if whole > 1<<53-1 || whole < -(1<<53-1) {
			return json.Marshal(text)
		}
		return json.Marshal(whole)
	}
	float, err := strconv.ParseFloat(text, 64)
	if err != nil || math.IsInf(float, 0) || math.IsNaN(float) {
		return nil, fmt.Errorf("halogen: a summary reads as %q, which is no number", text)
	}

	return json.Marshal(float)
}

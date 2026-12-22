package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"math"
	"math/big"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/numeric"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

func summarizes(table schema.Table) bool {
	return slices.ContainsFunc(table.Columns, func(column schema.Column) bool { return column.Props["summarizers"] != nil })
}

func nullableSummaries(summaries schema.ColumnSummaries, err error) (schema.Nullable[schema.ColumnSummaries], error) {
	if summaries == nil {
		return schema.Null[schema.ColumnSummaries](), err
	}

	return schema.NewNullable(summaries), err
}

func (r *resource) pageSummaries(ctx context.Context, query schema.TableQuery, listing recordList) (schema.ColumnSummaries, error) {
	if !isPaged(listing.Records) {
		return nil, nil
	}
	table, err := r.tableFor(ctx)
	if err != nil || len(table.list.Summaries) == 0 {
		return nil, err
	}
	if r.isStored() {
		return summarizeRecords(table.list.Summaries, recordRows(listing.Records))
	}

	// The search and the filters chose the page's records already, and a full-text search would read its keys again.
	return r.summarizePage(ctx, r.listScope(ctx, query), table.list, listing)
}

func (r *resource) allSummaries(req *web.Request, query schema.TableQuery) (schema.ColumnSummaries, error) {
	table, err := r.tableFor(req)
	if err != nil || len(table.list.Summaries) == 0 {
		return nil, err
	}
	if store := r.stored(); store != nil {
		return store.summaries(req, r, table.list, query)
	}
	list := table.list
	matching, err := r.summaryRows(req, r.listScope(req, query), list, query)
	if err != nil {
		return nil, err
	}
	names := r.summedColumns(list.Summaries)

	return summarize(req, matching.Reorder().Select(names...), list.Summaries)
}

// summedColumns are the columns of the summed records that the summaries'
// query reads: those that summarize, and every column of the model for a
// custom summary, whose aggregate may read any.
func (r *resource) summedColumns(summaries map[string][]bind.Summary) []string {
	if len(bind.CustomSummaries(summaries)) == 0 {
		return slices.Sorted(maps.Keys(summaries))
	}
	var columns []string
	for _, field := range db.Fields(r.model.Type()) {
		columns = append(columns, field.Column)
	}

	return columns
}

// summariesOrNull is the summaries of all the records, or null for those
// that a source's page doesn't hold whole.
func summariesOrNull(all schema.ColumnSummaries) schema.Nullable[schema.ColumnSummaries] {
	if all == nil {
		return schema.Null[schema.ColumnSummaries]()
	}

	return schema.NewNullable(all)
}

// The summaries of a table widget's columns, over the records of scoped,
// its query's, that its search, filters and tab keep, and over its page's
// when they take several pages.
func (r *resource) widgetSummaries(ctx context.Context, scoped rows.Rows, query schema.TableQuery, listing recordList) (*schema.TableSummaries, error) {
	table, err := r.tableFor(ctx)
	if err != nil || len(table.list.Summaries) == 0 {
		return nil, err
	}
	list := table.list
	matching, err := r.summaryRows(ctx, scoped, list, query)
	if err != nil {
		return nil, err
	}
	names := r.summedColumns(list.Summaries)
	all, err := summarize(ctx, matching.Reorder().Select(names...), list.Summaries)
	if err != nil {
		return nil, err
	}
	summaries := &schema.TableSummaries{All: schema.NewNullable(all)}
	if isPaged(listing.Records) {
		if summaries.Page, err = r.summarizePage(ctx, matching, list, listing); err != nil {
			return nil, err
		}
	}

	return summaries, nil
}

func (r *resource) summarizePage(ctx context.Context, matching rows.Rows, list *bind.Table, listing recordList) (schema.ColumnSummaries, error) {
	keys := make([]any, len(listing.Rows))
	for i, row := range listing.Rows {
		var err error
		if keys[i], err = r.recordKeyOf(row); err != nil {
			return nil, err
		}
	}
	names := r.summedColumns(list.Summaries)

	return summarize(ctx, matching.WhereIn(r.resolved.keyColumn, keys).Reorder().Select(names...), list.Summaries)
}

func (r *resource) summaryRows(ctx context.Context, scoped rows.Rows, list *bind.Table, query schema.TableQuery) (rows.Rows, error) {
	matched, _, err := bind.Searches(ctx, scoped, list, query)
	if err != nil {
		return nil, err
	}
	if matched, err = r.onLayout(ctx, matched, list, query); err != nil {
		return nil, err
	}
	return bind.Narrow(ctx, matched, list, query)
}

func (r *resource) summarizeGroups(ctx context.Context, list *bind.Table, query schema.TableQuery, group bind.Group, rows []any, groups []schema.RecordGroup) error {
	column := group.Column
	matching, err := r.summaryRows(ctx, r.listScope(ctx, query), list, query)
	if err != nil {
		return err
	}
	names := r.summedColumns(list.Summaries)
	if !slices.Contains(names, column) {
		names = append(names, column)
	}
	grouped := groupedRows{
		rows:      matching.Reorder().Select(names...),
		blank:     matching.WhereNull(column).Reorder().Select(names...),
		column:    column,
		samples:   db.Table(bind.TableOf(r.model.Type())).Select(r.resolved.keyColumn+" as "+groupKey, column+" as "+groupValue),
		keyColumn: r.resolved.keyColumn,
		keys:      make([]any, len(groups)),
	}
	for i, group := range groups {
		if grouped.keys[i], err = r.recordKeyOf(rows[group.Start]); err != nil {
			return err
		}
	}

	return grouped.summarize(ctx, list.Summaries, groups)
}

// In one query, the summaries of each of groups, a page's groups by the day
// of group's column: of the records within the group's day in the request's
// time zone, or without a value for the group of the records without one.
func (r *resource) summarizeDays(ctx context.Context, list *bind.Table, query schema.TableQuery, group bind.Group, _ []any, groups []schema.RecordGroup) error {
	matching, err := r.summaryRows(ctx, r.listScope(ctx, query), list, query)
	if err != nil {
		return err
	}
	names := r.summedColumns(list.Summaries)
	totals := newTotals(db.From(ctx).Dialect(), list.Summaries)
	var days *db.Query
	for i, day := range groups {
		within := matching.WhereNull(group.Column)
		if day.Key != nil {
			first, last, ok := group.Day(ctx, *day.Key)
			if !ok {
				continue
			}
			within = matching.WhereBetween(group.Column, first, last)
		}
		// The index is the engine's own number, never the request's.
		summed := db.TableSub(within.Reorder().Select(names...), rowsAlias).
			SelectRaw(strconv.Itoa(i)+" as "+groupKey+", "+strings.Join(totals.selections, ", "), totals.args...)
		if days == nil {
			days = summed
		} else {
			days = days.UnionAll(summed)
		}
	}
	if days == nil {
		return nil
	}
	key := reflect.StructField{Name: "Key", Type: reflect.TypeFor[int64](), Tag: reflect.StructTag(`db:"` + groupKey + `"`)}
	read := reflect.New(reflect.SliceOf(reflect.StructOf(append(totals.fields, key))))
	if err := days.GetInto(ctx, read.Interface()); err != nil {
		return err
	}
	for _, row := range read.Elem().Seq2() {
		i := int(row.FieldByName("Key").Int())
		if i < 0 || i >= len(groups) {
			continue
		}
		if err := setGroupSummaries(&groups[i], totals, row); err != nil {
			return err
		}
	}

	return nil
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
	err := db.TableSub(rows, rowsAlias).SelectRaw(strings.Join(totals.selections, ", "), totals.args...).FirstInto(ctx, row.Addr().Interface())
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
		return joined.Select(groupsAlias+"."+groupKey).SelectRaw(strings.Join(totals.selections, ", "), totals.args...).GroupBy(groupsAlias + "." + groupKey)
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
		if err := setGroupSummaries(&groups[i], totals, row); err != nil {
			return err
		}
	}

	return nil
}

func setGroupSummaries(group *schema.RecordGroup, totals totals, row reflect.Value) error {
	values, err := totals.read(row)
	if err != nil {
		return err
	}
	group.Summaries = make(map[string]jsontext.Value, len(values))
	for name, summary := range values {
		if group.Summaries[name], err = json.Marshal(summary); err != nil {
			return err
		}
	}

	return nil
}

// What a query selects for a list's summaries, with the values that its
// selections bind, and the fields of a row of it in the same order.
type totals struct {
	names      []string
	summaries  map[string][]bind.Summary
	selections []string
	args       []any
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
				for position, icon := range summary.Icons {
					t.add(fmt.Sprintf("count(case when %s = ? then 1 end)", value), fmt.Sprintf("%s_icon_%d", alias, position), reflect.TypeFor[*int64]())
					t.args = append(t.args, icon.Value)
				}
			case schema.SummaryKindSum:
				t.add("sum("+value+")", alias, sumType(summary))
			case schema.SummaryKindAverage:
				// The exact sum by the count, as a stat averages a decimal.
				if isDecimal(summary) {
					t.add("sum("+value+")", alias, sumType(summary))
					t.add("count("+value+")", alias+"_count", reflect.TypeFor[*int64]())
					continue
				}
				operand := value
				// MySQL and MariaDB round integer AVG to four decimal places by default.
				if summary.Integer && (dialect == db.MySQL || dialect == db.MariaDB) {
					operand = "cast(" + value + " as double)"
				}
				t.add("avg("+operand+")", alias, reflect.TypeFor[*string]())
			case schema.SummaryKindRange:
				t.add("min("+value+")", alias+"_min", reflect.PointerTo(summary.Type))
				t.add("max("+value+")", alias+"_max", reflect.PointerTo(summary.Type))
			case schema.SummaryKindCustom:
				t.add(summary.Aggregate.SQL, fmt.Sprintf("summary_%d_custom_%s", index, summary.Name), reflect.PointerTo(summary.Type))
				t.args = append(t.args, summary.Aggregate.Args...)
			}
		}
	}

	return t
}

func isDecimal(summary bind.Summary) bool {
	return summary.Type == reflect.TypeFor[numeric.Decimal]()
}

func sumType(summary bind.Summary) reflect.Type {
	if isDecimal(summary) {
		return reflect.TypeFor[*numeric.Decimal]()
	}

	return reflect.TypeFor[*string]()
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
				for _, icon := range summary.Icons {
					counted := schema.SummaryIcon{Value: icon.JSON}
					if each := next(); !each.IsNil() {
						counted.Count = each.Elem().Int()
					}
					column.Icons = append(column.Icons, counted)
				}
			case schema.SummaryKindSum:
				// SQL's sum of no rows is null, where the list's is 0.
				if isDecimal(summary) {
					sum, _ := next().Interface().(*numeric.Decimal)
					total, err := json.Marshal(optional.Value(sum))
					if err != nil {
						return nil, err
					}
					column.Sum = schema.NewNullable(jsontext.Value(total))
					continue
				}
				sum, err := number(next(), summary.Integer)
				if err != nil {
					return nil, err
				}
				if sum == nil {
					sum = jsontext.Value("0")
				}
				column.Sum = schema.NewNullable(sum)
			case schema.SummaryKindAverage:
				if isDecimal(summary) {
					sum, _ := next().Interface().(*numeric.Decimal)
					count, _ := next().Interface().(*int64)
					average, err := json.Marshal(rows.DecimalAverage(sum, optional.Value(count)))
					if err != nil {
						return nil, err
					}
					column.Average = schema.NewNullable(jsontext.Value(average))
					continue
				}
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
			case schema.SummaryKindCustom:
				value, err := customValue(next(), summary.Integer)
				if err != nil {
					return nil, err
				}
				if column.Custom == nil {
					column.Custom = map[string]jsontext.Value{}
				}
				column.Custom[summary.Name] = value
			}
		}
		values[name] = column
	}

	return values, nil
}

// A custom summary's value as the records carry its type: a whole number
// past what a JavaScript number holds as its text, null for none.
func customValue(value reflect.Value, integer bool) (jsontext.Value, error) {
	if value.IsNil() {
		return jsontext.Value("null"), nil
	}
	if integer {
		held := value.Elem()
		var whole int64
		switch {
		case held.CanInt():
			whole = held.Int()
		case held.CanUint() && held.Uint() <= math.MaxInt64:
			whole = int64(held.Uint())
		default:
			return json.Marshal(fmt.Sprint(held.Interface()))
		}
		if whole > 1<<53-1 || whole < -(1<<53-1) {
			return json.Marshal(strconv.FormatInt(whole, 10))
		}
		return json.Marshal(whole)
	}

	return json.Marshal(value.Elem().Interface())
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

// summarizeRecords sums up records, those of a source's page as the list
// writes them, as the database sums up a query's: a count of the values that
// aren't empty, an exact sum of whole numbers, 0 without any, an average, and
// the smallest and the largest value, by value, time or text. The database
// orders text by its collation, and this by its bytes.
func summarizeRecords(summaries map[string][]bind.Summary, records []schema.ResourceRecord) (schema.ColumnSummaries, error) {
	values := schema.ColumnSummaries{}
	for name, kinds := range summaries {
		var held []jsontext.Value
		for _, row := range records {
			if value, ok := row[name]; ok && value.Kind() != 'n' {
				held = append(held, value)
			}
		}
		column := schema.ColumnSummary{}
		for _, summary := range kinds {
			var err error
			switch summary.Kind {
			case schema.SummaryKindCount:
				column.Count = new(int64(len(held)))
				for _, icon := range summary.Icons {
					counted := schema.SummaryIcon{Value: icon.JSON}
					for _, value := range held {
						if sameJSON(value, icon.JSON) {
							counted.Count++
						}
					}
					column.Icons = append(column.Icons, counted)
				}
			case schema.SummaryKindSum:
				var sum jsontext.Value
				if isDecimal(summary) {
					var total numeric.Decimal
					if total, err = decimalSum(held); err == nil {
						sum, err = json.Marshal(total)
					}
				} else {
					sum, err = sumOf(held, summary.Integer)
				}
				if err == nil {
					column.Sum = schema.NewNullable(sum)
				}
			case schema.SummaryKindAverage:
				column.Average = schema.Null[jsontext.Value]()
				if len(held) > 0 {
					var average jsontext.Value
					if isDecimal(summary) {
						var total numeric.Decimal
						if total, err = decimalSum(held); err == nil {
							average, err = json.Marshal(rows.DecimalAverage(&total, int64(len(held))))
						}
					} else {
						average, err = averageOf(held, summary.Integer)
					}
					if err == nil {
						column.Average = schema.NewNullable(average)
					}
				}
			case schema.SummaryKindRange:
				column.Range, err = rangeOf(held, summary.Type)
			}
			if err != nil {
				return nil, fmt.Errorf("halogen: the %s summary of the %s column: %w", summary.Kind, name, err)
			}
		}
		values[name] = column
	}

	return values, nil
}

// The text of a number, which a record carries as a JSON number, or as a
// string for a whole number past what a JavaScript number holds.
func numberText(value jsontext.Value) string {
	var text string
	if json.Unmarshal(value, &text) == nil {
		return text
	}

	return string(value)
}

func numberIn(value jsontext.Value) (float64, error) {
	number, err := strconv.ParseFloat(numberText(value), 64)
	if err != nil {
		return 0, fmt.Errorf("a record holds %s, which is no number", value)
	}

	return number, nil
}

func floatSum(values []jsontext.Value) (float64, error) {
	var total float64
	for _, value := range values {
		number, err := numberIn(value)
		if err != nil {
			return 0, err
		}
		total += number
	}

	return total, nil
}

func decimalSum(values []jsontext.Value) (numeric.Decimal, error) {
	var total numeric.Decimal
	for _, value := range values {
		number, err := numeric.Parse(numberText(value))
		if err != nil {
			return total, fmt.Errorf("a record holds %s, which is no number: %w", value, err)
		}
		total = total.Add(number)
	}

	return total, nil
}

func wholeSum(values []jsontext.Value) (*big.Int, error) {
	total := new(big.Int)
	for _, value := range values {
		whole, ok := new(big.Int).SetString(numberText(value), 10)
		if !ok {
			return nil, fmt.Errorf("a record holds %s, which is no whole number", value)
		}
		total.Add(total, whole)
	}

	return total, nil
}

// A sum of whole numbers is exact, and travels as text past what a
// JavaScript number holds.
func sumOf(values []jsontext.Value, integer bool) (jsontext.Value, error) {
	if !integer {
		total, err := floatSum(values)
		if err != nil {
			return nil, err
		}
		return json.Marshal(total)
	}
	total, err := wholeSum(values)
	if err != nil {
		return nil, err
	}
	if total.IsInt64() && total.Int64() <= 1<<53-1 && total.Int64() >= -(1<<53-1) {
		return json.Marshal(total.Int64())
	}

	return json.Marshal(total.String())
}

// An average is a float, of whole numbers' exact sum.
func averageOf(values []jsontext.Value, integer bool) (jsontext.Value, error) {
	count := float64(len(values))
	if !integer {
		total, err := floatSum(values)
		if err != nil {
			return nil, err
		}
		return json.Marshal(total / count)
	}
	total, err := wholeSum(values)
	if err != nil {
		return nil, err
	}
	average, _ := new(big.Float).Quo(new(big.Float).SetInt(total), big.NewFloat(count)).Float64()

	return json.Marshal(average)
}

// rangeOf is the smallest and the largest of values, each read as held, the
// column's type, and written as the record carries it.
func rangeOf(values []jsontext.Value, held reflect.Type) (*schema.SummaryRange, error) {
	extremes := &schema.SummaryRange{Min: jsontext.Value("null"), Max: jsontext.Value("null")}
	var least, most reflect.Value
	for _, value := range values {
		read := reflect.New(held)
		if err := json.Unmarshal(value, read.Interface()); err != nil {
			return nil, err
		}
		current := read.Elem()
		for current.Kind() == reflect.Pointer {
			current = current.Elem()
		}
		if !least.IsValid() || compareHeld(current, least) < 0 {
			least, extremes.Min = current, value
		}
		if !most.IsValid() || compareHeld(current, most) > 0 {
			most, extremes.Max = current, value
		}
	}

	return extremes, nil
}

func compareHeld(a, b reflect.Value) int {
	switch a.Kind() {
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		return cmp.Compare(a.Int(), b.Int())
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64:
		return cmp.Compare(a.Uint(), b.Uint())
	case reflect.Float32, reflect.Float64:
		return cmp.Compare(a.Float(), b.Float())
	case reflect.String:
		return strings.Compare(a.String(), b.String())
	}
	switch x := a.Interface().(type) {
	case numeric.Decimal:
		return x.Cmp(b.Interface().(numeric.Decimal))
	case time.Time:
		return x.Compare(b.Interface().(time.Time))
	case date.Date:
		y := b.Interface().(date.Date)
		if x.Before(y) {
			return -1
		}
		if y.Before(x) {
			return 1
		}
		return 0
	}

	return 0
}

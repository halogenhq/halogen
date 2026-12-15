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
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// summarizing is a resource whose list summarizes its columns' values.
type summarizing interface {
	summaries(r *web.Request, query schema.TableQuery, listing recordList) (*schema.TableSummaries, error)
}

// summaries returns the summaries of the columns that the user sees and
// that summarize their values, over all the records that query's search,
// filters and tab match, and over listing's records when they're one page
// of several, or nil when no such column summarizes its values.
func (r *Resource[M, U]) summaries(req *web.Request, query schema.TableQuery, listing recordList) (*schema.TableSummaries, error) {
	list, _, err := r.list.For(req)
	if err != nil || len(list.Summaries) == 0 {
		return nil, err
	}
	matching, err := r.summaryRows(req, list, query)
	if err != nil {
		return nil, err
	}
	all, err := summarize(req, matching, list.Summaries)
	if err != nil {
		return nil, err
	}
	summaries := &schema.TableSummaries{All: all}
	if !isPaged(listing.Records) {
		return summaries, nil
	}
	keys := make([]any, 0, len(listing.Rows))
	for _, row := range listing.Rows {
		key, err := r.recordKeyOf(row)
		if err != nil {
			return nil, err
		}
		keys = append(keys, key)
	}
	if summaries.Page, err = summarize(req, matching.WhereIn(r.keyColumn, keys), list.Summaries); err != nil {
		return nil, err
	}

	return summaries, nil
}

func (r *Resource[M, U]) summaryRows(ctx context.Context, list *bind.Table, query schema.TableQuery) (*model.Builder[M], error) {
	matched, _, err := bind.Searches(ctx, r.trashScope(ctx, query), list, query)
	if err != nil {
		return nil, err
	}
	return bind.Narrow(ctx, matched, list, query)
}

func (r *Resource[M, U]) summarizeGroups(ctx context.Context, list *bind.Table, query schema.TableQuery, column string, rows []any, groups []schema.RecordGroup) error {
	matched, err := r.summaryRows(ctx, list, query)
	if err != nil {
		return err
	}
	for i, group := range groups {
		// The first row supplies the typed column or foreign key, even when the group spans pages.
		records := matched.WhereNull(column)
		if group.Key != nil {
			value, err := columnValue(rows[group.Start], column)
			if err != nil {
				return err
			}
			records = matched.WhereEq(column, value)
		}
		totals, err := summarize(ctx, records, list.Summaries)
		if err != nil {
			return err
		}
		groups[i].Summaries = make(map[string]jsontext.Value, len(totals))
		for name, summary := range totals {
			encoded, err := json.Marshal(summary)
			if err != nil {
				return err
			}
			groups[i].Summaries[name] = encoded
		}
	}
	return nil
}

// isPaged reports whether records are one page of several, whose
// summaries differ from all the records'. A list that scrolls on holds no
// page to summarize apart from all its records.
func isPaged(records schema.Records) bool {
	switch {
	case records.Paginator != nil:
		return records.Paginator.PrevPageURL != nil || records.Paginator.NextPageURL != nil
	case records.Simple != nil:
		return records.Simple.PrevPageURL != nil || records.Simple.NextPageURL != nil
	}

	return false
}

// summarize returns the values of summaries, by column name, over
// matching's records, in one query.
func summarize[M any](ctx context.Context, matching *model.Builder[M], summaries map[string][]bind.Summary) (schema.ColumnSummaries, error) {
	names := slices.Sorted(maps.Keys(summaries))
	dialect := db.From(ctx).Dialect()
	var selections []string
	var fields []reflect.StructField
	selection := func(sql, alias string, t reflect.Type) {
		selections = append(selections, sql+" as "+alias)
		fields = append(fields, reflect.StructField{Name: fmt.Sprintf("F%d", len(fields)), Type: t, Tag: reflect.StructTag(`db:"` + alias + `"`)})
	}
	for index, name := range names {
		value := dialect.Quote("halogen_rows." + name)
		for _, summary := range summaries[name] {
			alias := fmt.Sprintf("summary_%d_%s", index, summary.Kind)
			switch summary.Kind {
			case schema.SummaryKindCount:
				selection("count("+value+")", alias, reflect.TypeFor[*int64]())
			case schema.SummaryKindSum:
				selection("sum("+value+")", alias, reflect.TypeFor[*string]())
			case schema.SummaryKindAverage:
				operand := value
				// MySQL and MariaDB round integer AVG to four decimal places by default.
				if summary.Integer && (dialect == db.MySQL || dialect == db.MariaDB) {
					operand = "cast(" + value + " as double)"
				}
				selection("avg("+operand+")", alias, reflect.TypeFor[*string]())
			case schema.SummaryKindRange:
				selection("min("+value+")", alias+"_min", reflect.PointerTo(summary.Type))
				selection("max("+value+")", alias+"_max", reflect.PointerTo(summary.Type))
			}
		}
	}
	row := reflect.New(reflect.StructOf(fields)).Elem()
	err := db.TableSub(matching.Reorder().Select(names...), "halogen_rows").
		SelectRaw(strings.Join(selections, ", ")).
		FirstInto(ctx, row.Addr().Interface())
	if err != nil {
		return nil, err
	}
	values := schema.ColumnSummaries{}
	field := 0
	next := func() reflect.Value {
		field++
		return row.Field(field - 1)
	}
	for _, name := range names {
		column := schema.ColumnSummary{}
		for _, summary := range summaries[name] {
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

// number returns the number that value, a sum or an average that the
// database wrote as text, holds, as the browser receives it: an integer
// past what a JavaScript number holds as its text, or nil for none.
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

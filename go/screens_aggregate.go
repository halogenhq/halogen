package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"net/url"
	"reflect"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"
)

// aggregation is what a screen's figure or chart computes over the records of a list, by the names of their columns,
// as a typed stat, trend or partition does.
type aggregation struct {
	function rows.Function
	// What it computes over, none for a count.
	column string
	// A date column: with days, the figure of the last days, compared with the days before them, and with interval and
	// last, a bucket per interval of the last ones up to the current one.
	date     string
	days     int
	interval schema.Interval
	last     int
	// A column whose values name a group each.
	by string
}

var functionNames = [...]string{rows.FunctionCount: "count", rows.FunctionSum: "sum", rows.FunctionAvg: "avg", rows.FunctionMin: "min", rows.FunctionMax: "max"}

// aggregated is what an aggregation computed: a figure with how it compares, a trend's points or a partition's groups.
type aggregated struct {
	value      jsontext.Value
	comparison *schema.StatComparison
	// How the column's values read, which a figure over them wears.
	format *schema.NumberFormat
	points []rows.Point
	groups []widgets.PartitionValue
}

// aggregating checks asked against the list's query, query, for the user on r, by the names of the columns that the
// list shows them, but those that the exposure keeps out. It answers what computes it, or each fault of the query, then
// each name that the list doesn't show the user or whose type the aggregate can't read, under column, date or by.
func (e exposed) aggregating(r *web.Request, query url.Values, asked aggregation) (func(r *web.Request) (aggregated, error), validation.Errors, error) {
	list, query := e.listFor(query)
	res := list.resource
	if res.records != nil {
		return nil, nil, web.Errorf(http.StatusNotAcceptable, "These records come from a store, which can't add them up.")
	}
	seen, err := res.tableFor(e.within(r))
	if err != nil {
		return nil, nil, err
	}
	var invalid validation.Errors
	tableQuery, _, err := list.clientQuery(seen.list, query)
	if input, ok := errors.AsType[*web.InputError](err); ok {
		invalid = append(invalid, input.Fields...)
	} else if err != nil {
		return nil, nil, err
	}
	a, groups, format := res.aggregationOf(seen.list, asked, &invalid)
	if len(invalid) > 0 {
		return nil, invalid, nil
	}

	return func(r *web.Request) (aggregated, error) {
		r = e.within(r)
		if err := res.authorizeViewAny(r); err != nil {
			return aggregated{}, err
		}
		matching, err := res.matching(r, tableQuery)
		if err != nil {
			return aggregated{}, err
		}
		calendar := rows.Calendar{Interval: asked.interval, WeekStart: time.Monday}
		switch {
		case asked.by != "":
			named := groups.named(r, e.panel)
			grouped, err := rows.Groups(r, a, matching, asked.by, named, groups.boolean)
			if err != nil {
				return aggregated{}, err
			}
			values := make([]widgets.PartitionValue, 0, len(grouped.Values)+1)
			for i, value := range grouped.Values {
				values = append(values, widgets.PartitionValue{Label: named[i].Label, Aggregate: value})
			}
			if grouped.Other != nil {
				values = append(values, widgets.PartitionValue{Label: e.panel.trans(r, "widgets.chart.other", nil), Aggregate: *grouped.Other})
			}
			return aggregated{groups: values, format: format}, nil
		case asked.date != "" && asked.days > 0:
			value, comparison, err := rows.Compared(r, a, asked.days, func(from, to time.Time) rows.Source {
				return matching.Where(asked.date, ">=", from).Where(asked.date, "<", to)
			})
			return aggregated{value: value, comparison: comparison, format: format}, err
		case asked.date != "":
			now := date.Now(r).UTC()
			from, to := calendar.Last(now, max(asked.last, 1))
			points, err := rows.Trend(r, a, calendar, func(from, to time.Time) rows.Source {
				return matching.Where(asked.date, ">=", from).Where(asked.date, "<", to)
			}, asked.date, from, to, now)
			return aggregated{points: points, format: format}, err
		}
		value, _, err := rows.Value(r, a, matching)

		return aggregated{value: value, format: format}, err
	}, nil, nil
}

// valueGroups are the values of a column that name a partition's groups: true and false, or its options.
type valueGroups struct {
	boolean bool
	options []schema.ValueLabel
}

func (g valueGroups) named(r *web.Request, p *panel) []rows.Named {
	if g.boolean {
		return []rows.Named{{Value: "true", Label: p.trans(r, "values.true", nil)}, {Value: "false", Label: p.trans(r, "values.false", nil)}}
	}
	named := make([]rows.Named, 0, len(g.options))
	for _, option := range g.options {
		if text, ok := textIn(option.Value); ok {
			named = append(named, rows.Named{Value: text, Label: option.Label})
		}
	}

	return named
}

// aggregationOf resolves asked's names against list's columns, adding to invalid what it can't read: the column, then
// the date or the column that it groups by. It answers how the column's values read too.
func (r *resource) aggregationOf(list *bind.Table, asked aggregation, invalid *validation.Errors) (rows.Aggregate, valueGroups, *schema.NumberFormat) {
	var format *schema.NumberFormat
	function := functionNames[asked.function]
	a := rows.Aggregate{Function: asked.function}
	switch {
	case asked.function == rows.FunctionCount && asked.column != "":
		invalid.Add("column", "`count` counts the records, and takes no column.")
	case asked.function != rows.FunctionCount && asked.column == "":
		invalid.Add("column", fmt.Sprintf("`%s` takes a number column.", function))
	case asked.column != "":
		column, typ, ok := r.shownColumn(list, asked.column)
		if !ok {
			invalid.Add("column", unreadColumn(asked.column))
		} else if kind, ok := rows.KindOf(typ); ok {
			a.Column, a.Kind = asked.column, kind
			if json.Unmarshal(column.Props["numeric"], &format) != nil {
				format = nil
			}
		} else {
			invalid.Add("column", fmt.Sprintf("`%s` isn't a number column, which `%s` takes.", asked.column, function))
		}
	}
	if asked.date != "" {
		if _, typ, ok := r.shownColumn(list, asked.date); !ok {
			invalid.Add("date", unreadColumn(asked.date))
		} else if !rows.IsMoment(typ) {
			invalid.Add("date", fmt.Sprintf("`%s` isn't a date column.", asked.date))
		}
	}
	var groups valueGroups
	if asked.by != "" {
		column, typ, ok := r.shownColumn(list, asked.by)
		switch {
		case !ok:
			invalid.Add("by", unreadColumn(asked.by))
		case rows.IsBoolean(typ):
			groups.boolean = true
		default:
			groups.options = labelledValues(column)
			if len(groups.options) == 0 {
				invalid.Add("by", fmt.Sprintf("`%s` has neither options nor `true` and `false`.", asked.by))
			}
		}
	}

	return a, groups, format
}

func unreadColumn(name string) string {
	return fmt.Sprintf("These records have no column `%s` that you may read.", name)
}

// shownColumn returns the column of list named name, as the user sees it, with the Go type of the model's field that
// holds it, and false for a name that the list doesn't show them or that no field of the model holds.
func (r *resource) shownColumn(list *bind.Table, name string) (schema.Column, reflect.Type, bool) {
	model := r.modelType()
	for _, column := range list.Schema.Columns {
		var named string
		if json.Unmarshal(column.Props["name"], &named) != nil || named != name {
			continue
		}
		for _, field := range db.Fields(model) {
			if field.Column == name {
				return column, model.FieldByIndex(field.Index).Type, true
			}
		}
	}

	return schema.Column{}, nil, false
}

// The values that a column labels, in their order: a text column's labels, or a select column's options.
func labelledValues(column schema.Column) []schema.ValueLabel {
	var labels []schema.ValueLabel
	if json.Unmarshal(column.Props["labels"], &labels) == nil && len(labels) > 0 {
		return labels
	}
	var options []schema.SelectOption
	if json.Unmarshal(column.Props["options"], &options) != nil {
		return nil
	}
	for _, option := range options {
		value, _ := json.Marshal(option.Value)
		labels = append(labels, schema.ValueLabel{Value: value, Label: option.Label})
	}

	return labels
}

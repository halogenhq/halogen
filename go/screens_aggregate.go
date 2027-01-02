package halogen

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"net/url"
	"reflect"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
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
	// A column whose values name a group each, or a relation to one record, whose records name them.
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
//
// A relation's groups are named by the related records that the user may see, which relate reaches through the gates of
// get-record.
func (e exposed) aggregating(r *web.Request, query url.Values, asked aggregation, relate func(r *web.Request, model reflect.Type) (exposed, error)) (func(r *web.Request) (aggregated, error), validation.Errors, error) {
	list, query, err := e.listFor(r, query)
	if err != nil {
		return nil, nil, err
	}
	res := list.resource
	if res.isStored() {
		return nil, nil, web.Errorf(http.StatusNotAcceptable, "These records come from a store, which can't add them up.")
	}
	seen, err := res.tableFor(e.within(r))
	if err != nil {
		return nil, nil, err
	}
	var invalid validation.Errors
	tableQuery, _, err := list.clientQuery(e.within(r), seen.list, query)
	if input, ok := errors.AsType[*web.InputError](err); ok {
		invalid = append(invalid, input.Fields...)
	} else if err != nil {
		return nil, nil, err
	}
	a, groups, format := res.aggregationOf(seen.settings.Columns, asked, &invalid)
	var related exposed
	if groups.relation != nil {
		related, err = relate(r, groups.relation.Related)
		if refusal, ok := errors.AsType[*toolError](err); ok {
			invalid.Add("by", refusal.message)
		} else if err != nil {
			return nil, nil, err
		}
	}
	if len(invalid) > 0 {
		return nil, invalid, nil
	}
	_, dateType, ok := res.shownColumn(seen.settings.Columns, asked.date)
	ofDays := ok && rows.IsDay(dateType)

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
		dated := rows.Dated{Date: asked.date, OfDays: ofDays, Within: func(from, to any) rows.Source {
			return matching.Where(asked.date, ">=", from).Where(asked.date, "<", to)
		}}
		switch {
		case groups.relation != nil:
			read, err := rows.KeyGroups(r, a, matching, groups.relation.ForeignKey)
			if err != nil {
				return aggregated{}, err
			}
			top, rest := rows.Ranked(a, read)
			keys := make([]string, len(top))
			for i, group := range top {
				keys[i] = *group.Key
			}
			titles, err := related.viewableTitles(r, keys)
			if err != nil {
				return aggregated{}, err
			}
			values := make([]widgets.PartitionValue, 0, len(top)+1)
			for i, group := range top {
				if titles[i] == nil {
					rest = append(rest, group)
					continue
				}
				values = append(values, widgets.PartitionValue{Label: *titles[i], Aggregate: group.Value(a)})
			}
			if other := rows.Other(a, rest); other != nil {
				values = append(values, widgets.PartitionValue{Label: e.panel.trans(r, "widgets.chart.other", nil), Aggregate: *other})
			}
			return aggregated{groups: values, format: format}, nil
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
			spans, err := rows.Spans(schema.StatRangeDays(asked.days), date.Now(r).In(i18n.Timezone(r)))
			if err != nil {
				return aggregated{}, err
			}
			value, comparison, err := rows.Compared(r, a, spans, func(from, to time.Time) rows.Source {
				if ofDays {
					zone := i18n.Timezone(r)
					return dated.Within(rows.FirstDay(from, zone), rows.FirstDay(to, zone))
				}
				return dated.Within(from, to)
			})
			return aggregated{value: value, comparison: comparison, format: format}, err
		case asked.date != "":
			points, err := rows.Trend(r, a, calendar.Last(date.Now(r).In(i18n.Timezone(r)), max(asked.last, 1)), dated)
			return aggregated{points: points, format: format}, err
		}
		value, _, err := rows.Value(r, a, matching)

		return aggregated{value: value, format: format}, err
	}, nil, nil
}

// valueGroups are the values of a column that name a partition's groups: true and false, or its options, or a relation
// to one record, whose foreign key groups the rows.
type valueGroups struct {
	boolean  bool
	options  []schema.ValueLabel
	relation *bind.Relation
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

// aggregationOf resolves asked's names against columns, a table's as its viewer sees it, adding to invalid what it
// can't read: the column, then the date or the column that it groups by. It answers how the column's values read too.
func (r *resource) aggregationOf(columns []schema.Column, asked aggregation, invalid *validation.Errors) (rows.Aggregate, valueGroups, *schema.NumberFormat) {
	var format *schema.NumberFormat
	function := functionNames[asked.function]
	unread := func(name string) string {
		var names []string
		for _, column := range columns {
			if _, _, ok := r.shownColumn(columns, columnName(column)); ok {
				names = append(names, columnName(column))
			}
		}

		return unreadColumn(name, names)
	}
	a := rows.Aggregate{Function: asked.function}
	switch {
	case asked.function == rows.FunctionCount && asked.column != "":
		invalid.Add("column", "`count` counts the records, and takes no column.")
	case asked.function != rows.FunctionCount && asked.column == "":
		invalid.Add("column", fmt.Sprintf("`%s` takes a number column.", function))
	case asked.column != "":
		column, typ, ok := r.shownColumn(columns, asked.column)
		if !ok {
			invalid.Add("column", unread(asked.column))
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
		if _, typ, ok := r.shownColumn(columns, asked.date); !ok {
			invalid.Add("date", unread(asked.date))
		} else if !rows.IsMoment(typ) {
			invalid.Add("date", fmt.Sprintf("`%s` isn't a date column.", asked.date))
		}
	}
	var groups valueGroups
	if relation, ok := r.shownRelation(columns, asked.by); ok {
		groups.relation = &relation
	} else if asked.by != "" {
		column, typ, ok := r.shownColumn(columns, asked.by)
		switch {
		case !ok:
			invalid.Add("by", unread(asked.by))
		case rows.IsBoolean(typ):
			groups.boolean = true
		default:
			groups.options = labelledValues(column)
			if len(groups.options) == 0 {
				invalid.Add("by", fmt.Sprintf("`%s` has neither options nor `true` and `false`, and relates no record.", asked.by))
			}
		}
	}

	return a, groups, format
}

// unreadColumn is the fault of a column that isn't among columns, those of the list that the viewer may read.
func unreadColumn(name string, columns []string) string {
	return fmt.Sprintf("These records have no column `%s` that you may read.%s", name, offered("columns", columns))
}

func columnName(column schema.Column) string {
	var name string
	if json.Unmarshal(column.Props["name"], &name) != nil {
		return ""
	}

	return name
}

// shownColumn returns the column named name of columns, a table's as the user sees it, with the Go type of the model's
// field that holds it, and false for a name that the list doesn't show them or that no field of the model holds.
func (r *resource) shownColumn(columns []schema.Column, name string) (schema.Column, reflect.Type, bool) {
	model := r.modelType()
	for _, column := range columns {
		if columnName(column) != name {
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

// shownRelation returns the model's belongs-to relationship named name, when columns show the user its foreign key or a
// column of its related record.
func (r *resource) shownRelation(columns []schema.Column, name string) (bind.Relation, bool) {
	if name == "" {
		return bind.Relation{}, false
	}
	for relation := range bind.BelongsTo(r.modelType()) {
		// The relationship is named as the model names it, or by its foreign key, the column that the list's filters take.
		if relation.Name != name && relation.ForeignKey != name {
			continue
		}
		for _, column := range columns {
			if named := columnName(column); named == relation.ForeignKey || strings.HasPrefix(named, relation.Name+".") {
				return relation, true
			}
		}
	}

	return bind.Relation{}, false
}

// viewableTitles names each of keys, the resource's keys as the database gives them, by the title of its record that the
// user may view, nil for one that they may not or that isn't there, which one query reads.
func (e exposed) viewableTitles(r *web.Request, keys []string) ([]*string, error) {
	titles := make([]*string, len(keys))
	res := e.resource
	typed := res.typedKeys(keys)
	if len(typed) == 0 {
		return titles, nil
	}
	records, err := res.scoped(r).WhereIn(res.resolved.keyColumn, typed).Get(r)
	if err != nil {
		return nil, err
	}
	named := make(map[string]string, len(records))
	for _, record := range records {
		allowed, err := isAllowed(e.authorizeView(r, record))
		if err != nil {
			return nil, err
		}
		if !allowed {
			continue
		}
		key, err := columnValue(record, res.resolved.keyColumn)
		if err != nil {
			return nil, err
		}
		title, err := e.title(r.Context(), record)
		if err != nil {
			return nil, err
		}
		named[keyText(reflect.ValueOf(key))] = title
	}
	for i, key := range keys {
		if title, ok := named[key]; ok {
			titles[i] = &title
		}
	}

	return titles, nil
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

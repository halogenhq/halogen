package bind

import (
	"context"
	"net/url"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/schema"
)

// Unread returns what rawQuery, a query string without its ?, narrows the list
// by that the table doesn't read and [ParseQuery] leaves out: a filter as
// filters.status, a column's search as search_columns.email, and search, tab,
// layout, calendar, planner and date. A write on every record that a list matches
// refuses such a query, since what it leaves out would widen the selection.
func (t *Table) Unread(ctx context.Context, rawQuery string) ([]string, error) {
	unread := []string{}
	add := func(name string) {
		if !slices.Contains(unread, name) {
			unread = append(unread, name)
		}
	}
	filters := map[string]schema.FilterValue{}
	for pair := range strings.SplitSeq(rawQuery, "&") {
		escapedKey, escapedValue, _ := strings.Cut(pair, "=")
		key, err := url.QueryUnescape(escapedKey)
		if err != nil {
			key = escapedKey
		}
		value, invalid := url.QueryUnescape(escapedValue)
		if value = AskedText(value); invalid == nil && value == "" {
			continue
		}
		read, name := false, key
		switch key {
		case "search":
			read = t.IsSearchable()
		case "tab":
			read = slices.ContainsFunc(t.Tabs, func(tab Tab) bool { return tab.Name == value })
		case "layout":
			read = t.offers(schema.ListLayout(value))
		case "calendar":
			read = slices.Contains(calendarViews, schema.CalendarView(value))
		case "planner":
			read = slices.Contains(plannerViews, schema.PlannerView(value))
		case "date":
			_, err := date.Parse(value)
			read = err == nil
		default:
			if brackets, ok := strings.CutPrefix(key, "filter["); ok {
				filter, _, _ := strings.Cut(brackets, "]")
				name, read = "filters."+filter, readFilterKey(filters, "["+brackets, value)
			} else if column, ok := strings.CutPrefix(key, "search_columns["); ok {
				column = strings.TrimSuffix(column, "]")
				_, read = t.Individual[column]
				name = "search_columns." + column
			} else {
				continue
			}
		}
		if !read || invalid != nil {
			add(name)
		}
	}
	for name, value := range filters {
		read, err := t.readsFilter(ctx, name, value)
		if err != nil {
			return nil, err
		}
		if !read {
			add("filters." + name)
		}
	}
	slices.Sort(unread)

	return unread, nil
}

// UnreadByProgram returns what [Table.Unread] does, with the filters that set
// a form's field which the user may not. A page leaves such a field out, and a
// program hears the same of it as of a field that the form doesn't have.
func (t *Table) UnreadByProgram(ctx context.Context, rawQuery string) ([]string, error) {
	unread, err := t.Unread(ctx, rawQuery)
	if err != nil {
		return nil, err
	}
	for name, value := range ParseQuery(rawQuery, t).Filters {
		filter, ok := t.filterNamed(name)
		if !ok || filter.Inputs == nil || slices.Contains(unread, "filters."+name) {
			continue
		}
		access, err := ResolveAccess(ctx, filter.Inputs)
		if err != nil {
			return nil, err
		}
		for field := range value.Fields {
			if access.IsLocked(field) {
				unread = append(unread, "filters."+name)
				break
			}
		}
	}
	slices.Sort(unread)

	return unread, nil
}

// Kept returns query without what the table doesn't read of it, so that a page
// whose query a run on every match sends back shows the records that it takes.
// The filters whose options a host's function finds stay, since only a run
// asks for those.
func (t *Table) Kept(ctx context.Context, query schema.TableQuery) schema.TableQuery {
	if !t.IsSearchable() {
		query.Search = nil
	}
	if query.Layout != "" && !t.offers(query.Layout) {
		query.Layout, query.Limits, query.Calendar, query.Planner, query.Date = "", nil, "", "", ""
	}
	for name := range query.SearchColumns {
		if _, individual := t.Individual[name]; !individual {
			delete(query.SearchColumns, name)
		}
	}
	for name, value := range query.Filters {
		filter, ok := t.filterNamed(name)
		if ok && filter.findsOptions() {
			continue
		}
		if read, err := t.readsFilter(ctx, name, value); err == nil && !read {
			delete(query.Filters, name)
		}
	}

	return query
}

// IsSearchable reports whether the list takes a search.
func (t *Table) IsSearchable() bool {
	return len(t.Searchable)+len(t.SearchRelated) > 0 || t.SearchQuery != nil
}

func (t *Table) offers(layout schema.ListLayout) bool {
	return layout == schema.ListLayoutBoard && t.Board != nil || layout == schema.ListLayoutCalendar && t.Calendar != nil ||
		layout == schema.ListLayoutPlanner && t.Planner != nil
}

func (t *Table) filterNamed(name string) (Filter, bool) {
	index := slices.IndexFunc(t.Filters, func(filter Filter) bool { return filter.Name == name })
	if index < 0 {
		return Filter{}, false
	}

	return t.Filters[index], true
}

func (t *Table) readsFilter(ctx context.Context, name string, value schema.FilterValue) (bool, error) {
	filter, ok := t.filterNamed(name)
	if !ok {
		return false, nil
	}

	return filter.reads(ctx, value)
}

// A relationship's filter keeps no record for a key that it doesn't offer, so its options need no search.
func (f Filter) findsOptions() bool {
	return f.OptionLabels != nil && f.Related == nil
}

// Constrain leaves out the values of a list that the filter doesn't offer, so each is read on its own.
func (f Filter) reads(ctx context.Context, value schema.FilterValue) (bool, error) {
	if f.findsOptions() {
		chosen := value.Values
		if value.Value != "" {
			chosen = append([]string{value.Value}, chosen...)
		}
		if len(chosen) == 0 {
			return false, nil
		}
		labelled, err := f.OptionLabels(ctx, nil, slices.Clone(chosen))
		return !slices.ContainsFunc(chosen, func(value string) bool {
			return !slices.ContainsFunc(labelled, func(option schema.SelectOption) bool { return option.Value == value })
		}), err
	}
	parts := []schema.FilterValue{value}
	if value.Fields == nil && len(value.Values) > 0 {
		parts = parts[:0]
		for _, one := range value.Values {
			parts = append(parts, schema.FilterValue{Values: []string{one}})
		}
	}
	for _, part := range parts {
		constraints, err := f.Constrain(ctx, part)
		if err != nil || len(constraints) == 0 {
			return false, err
		}
	}
	for name := range value.Fields {
		if !f.takes(name) {
			return false, nil
		}
	}

	return true, nil
}

func (f Filter) takes(name string) bool {
	switch {
	case f.Inputs != nil:
		return slices.ContainsFunc(f.Inputs, func(input Input) bool { return input.Field.Column == name })
	case f.Input != nil:
		return MemberType(f.Input, name) != nil
	}

	return true
}

// MemberType returns the type of the value that JSON holds under key in a
// value of t, or nil when t has none.
func MemberType(t reflect.Type, key string) reflect.Type {
	switch {
	case t == nil:
		return nil
	case t.Kind() == reflect.Map:
		return t.Elem()
	case t.Kind() != reflect.Struct:
		return nil
	}
	for field := range t.Fields() {
		name, _, _ := strings.Cut(field.Tag.Get("json"), ",")
		if name == key || (name == "" && field.Name == key) {
			return field.Type
		}
	}

	return nil
}

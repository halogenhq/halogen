package bind

import (
	"net/url"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/date"

	"halogenhq.dev/halogen/schema"
)

const (
	maxFilterValues = 1000
	// As in filter[name][a][b].
	maxFilterDepth = 16
)

var calendarViews = []schema.CalendarView{schema.CalendarViewMonth, schema.CalendarViewWeek, schema.CalendarViewDay, schema.CalendarViewAgenda}

// AskedText returns a query string's text without the space around it and what
// PostgreSQL takes in no text: a NUL, and bytes that aren't UTF-8, each run of
// which turns into the replacement character.
func AskedText(text string) string {
	return strings.TrimSpace(strings.ReplaceAll(strings.ToValidUTF8(text, "\uFFFD"), "\x00", ""))
}

// ParseQuery returns the list's query that rawQuery, a query string without
// its ?, asks of table, as contract/v1/query.schema.json reads it: search,
// which the table's searchable columns take; search_columns[name], the
// search of a column that searches on its own; sort, a comma-separated list
// of its sortable columns, each -column from the highest value down, or
// else the table's default sort, but for a full-text search, which orders
// what it finds by relevance; filter[name], filter[name][] and
// filter[name][field], its filters' values, or else their defaults while
// the query string sets none of them, which an empty filter[] does; tab,
// one of its tabs, or else its default tab or its first; layout, a layout
// that it offers, with its limits[value], its calendar and date, or its planner
// and date; page, or cursor for a table that pages by cursor; per_page, one
// of its page sizes; and total, what the list counted before. It ignores empty
// values, and leaves out what the table doesn't allow.
func ParseQuery(rawQuery string, table *Table) schema.TableQuery {
	query := schema.TableQuery{
		Filters:       map[string]schema.FilterValue{},
		SearchColumns: map[string]string{},
		Sort:          []schema.SortLevel{},
	}
	setsFilters, setsGroup := false, false
	limits := map[string]int64{}
	var tab, page, perPage, total, day string
	var calendar schema.CalendarView
	var planner schema.PlannerView
	for pair := range strings.SplitSeq(rawQuery, "&") {
		escapedKey, escapedValue, _ := strings.Cut(pair, "=")
		key, err := url.QueryUnescape(escapedKey)
		if err != nil {
			continue
		}
		setsFilters = setsFilters || strings.HasPrefix(key, "filter[")
		// An empty group= opens the list ungrouped, past its default group.
		setsGroup = setsGroup || key == "group"
		value, err := url.QueryUnescape(escapedValue)
		if value = AskedText(value); err != nil || value == "" {
			continue
		}
		switch key {
		case "search":
			if table.IsSearchable() {
				query.Search = &value
			}
		case "sort":
			query.Sort = sortLevels(value, table)
		case "group":
			column, descending := parseLevel(value)
			if slices.ContainsFunc(table.Groups, func(group Group) bool { return group.Name == column }) {
				query.Group = &schema.SortLevel{Name: column, Descending: descending}
			}
		case "cursor":
			if table.Cursor {
				query.Cursor = &value
			}
		case "page":
			page = value
		case "per_page":
			perPage = value
		case "total":
			total = value
		case "tab":
			tab = value
		case "layout":
			if layout := schema.ListLayout(value); table.offers(layout) {
				query.Layout = layout
			}
		case "calendar":
			calendar = schema.CalendarView(value)
		case "planner":
			planner = schema.PlannerView(value)
		case "date":
			day = value
		default:
			if brackets, ok := strings.CutPrefix(key, "filter"); ok {
				readFilterKey(query.Filters, brackets, value)
			} else if name, ok := strings.CutPrefix(key, "limits["); ok {
				if limit, err := strconv.ParseInt(value, 10, 64); err == nil && limit > 0 && len(limits) < maxFilterValues {
					limits[strings.TrimSuffix(name, "]")] = limit
				}
			} else if name, ok := strings.CutPrefix(key, "search_columns["); ok {
				name = strings.TrimSuffix(name, "]")
				if _, individual := table.Individual[name]; individual {
					query.SearchColumns[name] = value
				}
			}
		}
	}
	for name, value := range query.Filters {
		index := slices.IndexFunc(table.Filters, func(filter Filter) bool { return filter.Name == name })
		if index < 0 {
			delete(query.Filters, name)
			continue
		}
		filter := table.Filters[index]
		if len(filter.Choices) > 0 && filter.Related == nil {
			if !slices.Contains(filter.Choices, value.Value) {
				value.Value = ""
			}
			value.Values = slices.DeleteFunc(value.Values, func(v string) bool { return !slices.Contains(filter.Choices, v) })
			if value.Value == "" && len(value.Values) == 0 {
				delete(query.Filters, name)
				continue
			}
			query.Filters[name] = value
		}
	}
	if len(query.Sort) == 0 && !table.OrdersByRelevance(query) {
		query.Sort = table.defaultSort()
	}
	if level := table.Schema.DefaultGroup; level != nil && !setsGroup {
		query.Group = &schema.SortLevel{Name: level.Column, Descending: level.Descending}
	}
	if !setsFilters {
		for _, filter := range table.Filters {
			if filter.Default != nil {
				query.Filters[filter.Name] = *filter.Default
			}
		}
	}
	if open, ok := table.OpenTab(tab); ok {
		query.Tab = &open.Name
	}
	if number, err := strconv.ParseInt(page, 10, 64); err == nil && number >= 0 {
		query.Page = &number
	}
	if !table.Cursor {
		if counted, err := strconv.ParseInt(total, 10, 64); err == nil && counted >= 0 {
			query.Total = &counted
		}
	}
	if size, err := strconv.ParseInt(perPage, 10, 64); err == nil && size >= 0 {
		if !slices.Contains(table.PageSizes, int(size)) {
			size = int64(table.PageSizes[0])
		}
		query.PerPage = &size
	}
	// A layout groups and pages the records its own way.
	if query.Layout != "" {
		query.Group, query.Page, query.Total, query.Cursor = nil, nil, nil, nil
	}
	switch {
	case query.Layout == schema.ListLayoutBoard && len(limits) > 0:
		query.Limits = limits
	case query.Layout == schema.ListLayoutCalendar:
		query.Calendar = table.Calendar.View
		if slices.Contains(calendarViews, calendar) {
			query.Calendar = calendar
		}
	case query.Layout == schema.ListLayoutPlanner:
		if !slices.Contains(plannerViews, planner) {
			planner = ""
		}
		query.Planner = table.Planner.ViewOf(planner)
	}
	if query.Layout == schema.ListLayoutCalendar || query.Layout == schema.ListLayoutPlanner {
		if parsed, err := date.Parse(day); err == nil {
			query.Date = parsed.String()
		}
	}

	return query
}

// JoinSize returns the page sizes with size among them, before the first
// that is larger.
func JoinSize[S ~int | ~int64](sizes []S, size S) []S {
	if slices.Contains(sizes, size) {
		return sizes
	}
	at := slices.IndexFunc(sizes, func(offered S) bool { return offered > size })
	if at < 0 {
		at = len(sizes)
	}

	return slices.Insert(slices.Clone(sizes), at, size)
}

// PageSize returns the size of the page that query asks for, or else the
// table's default.
func (t *Table) PageSize(query schema.TableQuery) int {
	if query.PerPage == nil {
		return t.PageSizes[0]
	}

	return int(*query.PerPage)
}

// IsUntouched reports whether query asks for every record in the table's own
// order.
func (t *Table) IsUntouched(query schema.TableQuery) bool {
	return query.Search == nil && len(query.SearchColumns) == 0 && len(query.Filters) == 0 && query.Tab == nil &&
		query.Group == nil && query.Layout == "" && slices.Equal(query.Sort, t.defaultSort())
}

func (t *Table) defaultSort() []schema.SortLevel {
	levels := []schema.SortLevel{}
	if level := t.Schema.DefaultSort; level != nil {
		levels = append(levels, schema.SortLevel{Name: level.Column, Descending: level.Descending})
	}
	for _, level := range t.Schema.DefaultSortThen {
		levels = append(levels, schema.SortLevel{Name: level.Column, Descending: level.Descending})
	}

	return levels
}

const maxSortLevels = 5

func sortLevels(value string, table *Table) []schema.SortLevel {
	var named []string
	levels := []schema.SortLevel{}
	for name := range strings.SplitSeq(value, ",") {
		column, descending := parseLevel(strings.TrimSpace(name))
		if column == "" || slices.Contains(named, column) {
			continue
		}
		if named = append(named, column); len(named) > maxSortLevels {
			break
		}
		if slices.Contains(table.Sortable, column) {
			levels = append(levels, schema.SortLevel{Name: column, Descending: descending})
		}
	}

	return levels
}

func parseLevel(value string) (string, bool) {
	return strings.TrimLeft(value, "-"), strings.HasPrefix(value, "-")
}

// OpenTab returns the tab named name, or else the table's default tab or
// its first, and false for a table without tabs.
func (t *Table) OpenTab(name string) (Tab, bool) {
	if len(t.Tabs) == 0 {
		return Tab{}, false
	}
	if named := slices.IndexFunc(t.Tabs, func(tab Tab) bool { return tab.Name == name }); named >= 0 {
		return t.Tabs[named], true
	}
	if t.Schema.DefaultTab != nil {
		if named := slices.IndexFunc(t.Tabs, func(tab Tab) bool { return tab.Name == *t.Schema.DefaultTab }); named >= 0 {
			return t.Tabs[named], true
		}
	}

	return t.Tabs[0], true
}

// FindsLike reports whether the list finds the same records by search as
// searched does by terms: in the same columns, by the same words.
func (t *Table) FindsLike(search string, searched Searched, terms string) bool {
	own := t.Searched()

	return t.SearchQuery == nil && own.Mode == searched.Mode && slices.Equal(own.names(), searched.names()) && slices.Equal(own.words(search), searched.words(terms))
}

func (s Searched) names() []string {
	names := slices.Clone(s.Columns)
	for _, column := range s.Related {
		names = append(names, column.Name())
	}

	return slices.Compact(slices.Sorted(slices.Values(names)))
}

// QueryOfAll returns the query string that opens the list on every record
// that search finds: with the filters cleared when some have a default, and
// on the first tab that keeps every record when the one that it opens on
// doesn't. It returns false when each tab leaves some out.
func (t *Table) QueryOfAll(search string) (string, bool) {
	query := url.Values{"search": {search}}
	if slices.ContainsFunc(t.Filters, func(filter Filter) bool { return filter.Default != nil }) {
		query.Set("filter[]", "")
	}
	if open, ok := t.OpenTab(""); ok && len(open.Constraints) > 0 {
		index := slices.IndexFunc(t.Tabs, func(tab Tab) bool { return len(tab.Constraints) == 0 })
		if index < 0 {
			return "", false
		}
		query.Set("tab", t.Tabs[index].Name)
	}

	return query.Encode(), true
}

// filter[status][]=a or filter[status][0]=a adds to a list, and a key that doesn't close or goes too deep is ignored. It tells whether filters took the value.
func readFilterKey(filters map[string]schema.FilterValue, brackets, value string) bool {
	var keys []string
	rest := brackets
	for strings.HasPrefix(rest, "[") {
		key, after, ok := strings.Cut(rest[1:], "]")
		if !ok {
			return false
		}
		keys = append(keys, key)
		rest = after
	}
	if len(keys) == 0 || rest != "" || keys[0] == "" || len(keys)-1 > maxFilterDepth {
		return false
	}
	name, path := keys[0], keys[1:]
	current := filters[name]
	if count(current) >= maxFilterValues {
		return false
	}
	filters[name] = put(current, path, value)

	return true
}

func put(slot schema.FilterValue, path []string, value string) schema.FilterValue {
	if len(path) == 0 {
		return schema.FilterValue{Value: value}
	}
	if _, err := strconv.ParseUint(path[0], 10, 32); len(path) == 1 && (path[0] == "" || err == nil) {
		if slot.Fields != nil || slot.Values == nil {
			slot = schema.FilterValue{Values: []string{}}
		}
		slot.Values = append(slot.Values, value)
		return slot
	}
	if slot.Fields == nil {
		slot = schema.FilterValue{Fields: map[string]schema.FilterValue{}}
	}
	slot.Fields[path[0]] = put(slot.Fields[path[0]], path[1:], value)

	return slot
}

func count(value schema.FilterValue) int {
	if value.Fields == nil {
		return max(len(value.Values), 1)
	}
	total := 0
	for _, field := range value.Fields {
		total += count(field)
	}

	return total
}

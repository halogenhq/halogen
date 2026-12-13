package bind

import (
	"net/url"
	"slices"
	"strconv"
	"strings"

	"halogenhq.dev/halogen/schema"
)

const (
	// TabKey is the open tab's key among a list's filters, as ?tab= names
	// it.
	TabKey = "tab"
	// maxFilterValues is how many values a filter takes from the query
	// string at most.
	maxFilterValues = 1000
	// maxFilterDepth is how deep a filter's fields nest at most, as in
	// filter[name][a][b].
	maxFilterDepth = 16
)

// ParseQuery returns the list's query that rawQuery, a query string without
// its ?, asks of table, as contract/v1/query.schema.json reads it: search,
// which the table's searchable columns take; search_columns[name], the
// search of a column that searches on its own; sort, a comma-separated list
// of its sortable columns, each -column from the highest value down, or
// else the table's default sort, but for a full-text search, which orders
// what it finds by relevance; filter[name], filter[name][] and
// filter[name][field], its filters' values, or else their defaults while
// the query string sets none of them, which an empty filter[] does; tab or
// filter[tab], one of its tabs, or else its default tab or its first; page, or cursor for a
// table that pages by cursor; and per_page, one of its page sizes. It
// ignores empty values, and leaves out what the table doesn't allow.
func ParseQuery(rawQuery string, table *Table) schema.TableQuery {
	query := schema.TableQuery{
		Filters:       map[string]schema.FilterValue{},
		SearchColumns: map[string]string{},
		Sort:          []schema.SortLevel{},
	}
	setsFilters, setsGroup := false, false
	var tab, page, perPage string
	for pair := range strings.SplitSeq(rawQuery, "&") {
		escapedKey, escapedValue, _ := strings.Cut(pair, "=")
		key, err := url.QueryUnescape(escapedKey)
		if err != nil {
			continue
		}
		if strings.HasPrefix(key, "filter[") && key != "filter["+TabKey+"]" {
			setsFilters = true
		}
		// An empty group= opens the list ungrouped, past its default group.
		setsGroup = setsGroup || key == "group"
		value, err := url.QueryUnescape(escapedValue)
		if value = strings.TrimSpace(value); err != nil || value == "" {
			continue
		}
		switch key {
		case "search":
			if len(table.Searchable)+len(table.SearchRelated) > 0 || table.SearchQuery != nil {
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
		case TabKey, "filter[" + TabKey + "]":
			tab = value
		default:
			if brackets, ok := strings.CutPrefix(key, "filter"); ok {
				readFilterKey(query.Filters, brackets, value)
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
		if level := table.Schema.DefaultSort; level != nil {
			query.Sort = append(query.Sort, schema.SortLevel{Name: level.Column, Descending: level.Descending})
		}
		for _, level := range table.Schema.DefaultSortThen {
			query.Sort = append(query.Sort, schema.SortLevel{Name: level.Column, Descending: level.Descending})
		}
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
		query.Filters[TabKey] = schema.FilterValue{Value: open.Name}
	}
	if !table.Cursor {
		number, _ := strconv.ParseInt(page, 10, 64)
		query.Page = new(max(number, 1))
	}
	size, _ := strconv.Atoi(perPage)
	if !slices.Contains(table.PageSizes, size) {
		size = table.PageSizes[0]
	}
	query.PerPage = new(int64(size))

	return query
}

// maxSortLevels is how many levels a list sorts by at most.
const maxSortLevels = 5

// sortLevels returns the levels of value, a sort's comma-separated column
// names, each led by - when it descends: the first maxSortLevels names,
// each once, that the table sorts by.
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

// parseLevel returns the column that value names, and whether a - before
// it sorts from the highest value down.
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

// readFilterKey reads the query string's filter{brackets}=value into
// filters, where brackets is what follows filter, such as [status],
// [status][] or [reading_time][min]. A last key that is empty or a position,
// as in [status][] or [status][0], adds a value to a list, in the order of
// the query string. A key whose brackets don't close, that nests past
// maxFilterDepth, or that would give its filter more than maxFilterValues
// values, is ignored.
func readFilterKey(filters map[string]schema.FilterValue, brackets, value string) {
	var keys []string
	rest := brackets
	for strings.HasPrefix(rest, "[") {
		key, after, ok := strings.Cut(rest[1:], "]")
		if !ok {
			return
		}
		keys = append(keys, key)
		rest = after
	}
	if len(keys) == 0 || rest != "" || keys[0] == "" || len(keys)-1 > maxFilterDepth {
		return
	}
	name, path := keys[0], keys[1:]
	current := filters[name]
	if count(current) >= maxFilterValues {
		return
	}
	filters[name] = put(current, path, value)
}

// put returns slot with value put at path, as readFilterKey reads it.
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

// count returns how many values value holds.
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

package bind

import (
	"encoding/json/v2"
	"maps"
	"net/url"
	"slices"
	"strconv"
	"strings"

	"halogenhq.dev/halogen/schema"
)

const (
	// minColumnWidth and maxColumnWidth are the widths in pixels that a
	// saved view's column takes at least and at most.
	minColumnWidth = 48
	maxColumnWidth = 960
)

// ViewQuery returns what a saved view keeps of raw, a list's query string,
// as table reads it: the search, the column searches, the sort, the group,
// the page size, the tab and the filters that the query string sets and the
// table offers, without its page. An empty group= and an empty filter[]
// stay, since they open the list past its default group and filters.
func ViewQuery(raw string, table *Table) string {
	query := ParseQuery(raw, table)
	var sorts, tab string
	setsSort, setsGroup, setsPerPage, setsFilters := false, false, false, false
	for pair := range strings.SplitSeq(raw, "&") {
		escapedKey, escapedValue, _ := strings.Cut(pair, "=")
		key, err := url.QueryUnescape(escapedKey)
		if err != nil {
			continue
		}
		value, _ := url.QueryUnescape(escapedValue)
		value = strings.TrimSpace(value)
		switch {
		case key == "sort" && value != "":
			sorts, setsSort = value, true
		case key == "group":
			setsGroup = true
		case key == "per_page" && value != "":
			setsPerPage = true
		case (key == TabKey || key == "filter["+TabKey+"]") && value != "":
			tab = value
		case strings.HasPrefix(key, "filter["):
			setsFilters = true
		}
	}
	var pairs []string
	add := func(key, value string) { pairs = append(pairs, url.QueryEscape(key)+"="+url.QueryEscape(value)) }
	if query.Search != nil {
		add("search", *query.Search)
	}
	for _, column := range slices.Sorted(maps.Keys(query.SearchColumns)) {
		add("search_columns["+column+"]", query.SearchColumns[column])
	}
	if levels := sortLevels(sorts, table); setsSort && len(levels) > 0 {
		add("sort", sortParam(levels))
	}
	switch {
	case setsGroup && query.Group != nil:
		add("group", sortParam([]schema.SortLevel{*query.Group}))
	case setsGroup && !groupNamed(raw):
		add("group", "")
	}
	if setsPerPage {
		add("per_page", strconv.FormatInt(*query.PerPage, 10))
	}
	if slices.ContainsFunc(table.Tabs, func(t Tab) bool { return t.Name == tab }) {
		add(TabKey, tab)
	}
	if setsFilters {
		names := slices.Sorted(maps.Keys(query.Filters))
		names = slices.DeleteFunc(names, func(name string) bool { return name == TabKey })
		if len(names) == 0 {
			add("filter[]", "")
		}
		for _, name := range names {
			filterPairs("filter["+name+"]", query.Filters[name], add)
		}
	}

	return strings.Join(pairs, "&")
}

// groupNamed reports whether raw's group names a group, which the table may
// not offer, rather than none.
func groupNamed(raw string) bool {
	values, _ := url.ParseQuery(raw)

	return slices.ContainsFunc(values["group"], func(value string) bool { return strings.TrimSpace(value) != "" })
}

// sortParam returns levels as a sort's query value, each column led by -
// when it descends.
func sortParam(levels []schema.SortLevel) string {
	names := make([]string, len(levels))
	for i, level := range levels {
		names[i] = level.Name
		if level.Descending {
			names[i] = "-" + level.Name
		}
	}

	return strings.Join(names, ",")
}

// filterPairs adds the query string's pairs of a filter's value under
// prefix: its value, each of its values under prefix[], or each of its
// fields under prefix[key].
func filterPairs(prefix string, value schema.FilterValue, add func(key, value string)) {
	switch {
	case value.Fields != nil:
		for _, key := range slices.Sorted(maps.Keys(value.Fields)) {
			filterPairs(prefix+"["+key+"]", value.Fields[key], add)
		}
	case value.Values != nil:
		for _, one := range value.Values {
			add(prefix+"[]", one)
		}
	default:
		add(prefix, value.Value)
	}
}

// ViewLayout returns what a saved view keeps of layout over columns, a
// table's as its user sees it: the visibility of the columns that the user
// toggles, the order and the pins of the table's columns, each once, and the
// widths of its columns between 48 and 960 pixels.
func ViewLayout(layout schema.TableLayout, columns []schema.Column) schema.TableLayout {
	toggleable := map[string]bool{}
	for _, column := range columns {
		var name string
		var toggles bool
		_ = json.Unmarshal(column.Props["name"], &name)
		_ = json.Unmarshal(column.Props["toggleable"], &toggles)
		toggleable[name] = toggles
	}
	known := func(names []string) []string {
		kept := []string{}
		for _, name := range names {
			if _, ok := toggleable[name]; ok && !slices.Contains(kept, name) {
				kept = append(kept, name)
			}
		}
		return kept
	}
	kept := schema.TableLayout{
		ColumnOrder:      known(layout.ColumnOrder),
		ColumnSizing:     map[string]int64{},
		ColumnVisibility: map[string]bool{},
		Density:          layout.Density,
		Pinned:           known(layout.Pinned),
	}
	for name, shown := range layout.ColumnVisibility {
		if toggleable[name] {
			kept.ColumnVisibility[name] = shown
		}
	}
	for name, width := range layout.ColumnSizing {
		if _, ok := toggleable[name]; ok {
			kept.ColumnSizing[name] = min(max(width, minColumnWidth), maxColumnWidth)
		}
	}

	return kept
}

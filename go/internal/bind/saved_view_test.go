package bind

import (
	"encoding/json/jsontext"
	"maps"
	"slices"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func viewedTable() *Table {
	return &Table{
		Sortable:   []string{"title"},
		Searchable: []string{"title"},
		PageSizes:  []int{10, 50},
		Filters:    []Filter{{Name: "status"}, {Name: "mine"}},
		Groups:     []Group{{Name: "stage", Column: "stage"}},
		Tabs:       []Tab{{Name: "all"}, {Name: "spam"}},
	}
}

func TestAViewsQueryWritesBackAsTheListReadsItWithoutItsPage(t *testing.T) {
	raw := "search=rust&sort=-title&group=stage&per_page=50&tab=spam&filter[status][]=draft&filter[mine]=1&page=3"
	want := "search=rust&sort=-title&group=stage&per_page=50&tab=spam&filter%5Bmine%5D=1&filter%5Bstatus%5D%5B%5D=draft"
	if got := ViewQuery(raw, viewedTable(), nil); got != want {
		t.Fatalf("ViewQuery(%q) = %q, want %q", raw, got, want)
	}
}

func TestAViewKeepsTheContentLocaleThatTheListWasAskedFor(t *testing.T) {
	table := viewedTable()
	table.Translatable = []string{"summary"}
	locales := []string{"en", "vi"}
	for raw, want := range map[string]string{"locale=VI": "locale=vi", "locale=fr": "", "": ""} {
		if got := ViewQuery(raw, table, locales); got != want {
			t.Errorf("ViewQuery(%q) = %q, want %q", raw, got, want)
		}
	}
	if got := ViewQuery("locale=vi", viewedTable(), locales); got != "" {
		t.Errorf("a table without translatable columns keeps %q", got)
	}
}

func TestWhatTheTableDroppedStaysDroppedAndWhatTheViewChoseStaysChosen(t *testing.T) {
	for raw, want := range map[string]string{
		"tab=gone&group=&filter[gone]=1": "group=&filter%5B%5D=",
		"filter[tab]=spam":               "filter%5B%5D=",
		"sort=gone&group=gone&page=2":    "",
		"":                               "",
	} {
		if got := ViewQuery(raw, viewedTable(), nil); got != want {
			t.Errorf("ViewQuery(%q) = %q, want %q", raw, got, want)
		}
	}
}

func TestAViewsLayoutKeepsOnlyTheTablesColumns(t *testing.T) {
	columns := []schema.Column{
		{Component: "TextColumn", Props: map[string]jsontext.Value{"name": jsontext.Value(`"title"`), "toggleable": jsontext.Value(`false`)}},
		{Component: "TextColumn", Props: map[string]jsontext.Value{"name": jsontext.Value(`"slug"`), "toggleable": jsontext.Value(`true`)}},
	}
	kept := ViewLayout(schema.TableLayout{
		ColumnVisibility: map[string]bool{"title": false, "slug": false, "gone": true},
		ColumnOrder:      []string{"slug", "gone", "slug", "title"},
		Pinned:           []string{"gone", "title"},
		ColumnSizing:     map[string]int64{"title": 4000, "slug": 10, "gone": 100},
		Density:          schema.TableDensityComfortable,
	}, columns)
	if !maps.Equal(kept.ColumnVisibility, map[string]bool{"slug": false}) ||
		!slices.Equal(kept.ColumnOrder, []string{"slug", "title"}) ||
		!slices.Equal(kept.Pinned, []string{"title"}) ||
		!maps.Equal(kept.ColumnSizing, map[string]int64{"title": maxColumnWidth, "slug": minColumnWidth}) ||
		kept.Density != schema.TableDensityComfortable {
		t.Fatalf("ViewLayout kept %+v", kept)
	}
}

func TestSavedViewKeepsOnlyOfferedSelectOptions(t *testing.T) {
	table := viewedTable()
	table.Filters[0].Choices = []string{"draft", "published"}
	for raw, want := range map[string]string{
		"filter[status]=unknown":                          "filter%5B%5D=",
		"filter[status][]=draft&filter[status][]=unknown": "filter%5Bstatus%5D%5B%5D=draft",
	} {
		if got := ViewQuery(raw, table, nil); got != want {
			t.Errorf("ViewQuery(%q) = %q, want %q", raw, got, want)
		}
	}
}

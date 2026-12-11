package table_test

import (
	"encoding/json/v2"
	"reflect"
	"strings"
	"testing"
	"time"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type writer struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

type story struct {
	ID          int64      `json:"id"`
	Title       string     `json:"title"`
	Status      string     `json:"status"`
	Featured    bool       `json:"featured"`
	PublishedAt *time.Time `json:"published_at"`
	Fee         *float64   `json:"fee"`
	Words       int        `json:"words"`
	WriterID    *int64     `json:"writer_id"`
	Writer      *writer    `json:"writer,omitzero" model:"belongs_to"`
}

func bindTable(t *testing.T, build func(s *story) *table.Table) (bind.Table, error) {
	t.Helper()
	probe, s := bind.NewProbe[story]()

	return build(s).BindTable(probe, "title")
}

func TestColumnsSendTheirFormatsAndTheirPlacesOnACard(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewTextColumn(&s.Title).Wrap().LineClamp(2),
			table.NewTextColumn(&s.Status).Badge().Colors(table.ValueColor("draft", schema.ColorGray)),
			table.NewTextColumn(&s.Fee).Money("USD"),
			table.NewIconColumn(&s.Featured).Boolean(),
			table.NewTextColumn(&s.PublishedAt).Since().ToggleableHiddenByDefault(),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(bound.Schema.Columns)
	if err != nil {
		t.Fatal(err)
	}
	want := `[` +
		`{"component":"TextColumn","name":"title","label":"Title","sortable":false,"searchable":false,"toggleable":false,"card":"title","wrap":true,"lineClamp":2},` +
		`{"component":"TextColumn","name":"status","label":"Status","sortable":false,"searchable":false,"toggleable":false,"card":"badge","badge":true,"colors":[{"value":"draft","color":"gray"}]},` +
		`{"component":"TextColumn","name":"fee","label":"Fee","sortable":false,"searchable":false,"toggleable":false,"card":"meta","alignment":"end","numeric":{"currency":"USD"}},` +
		`{"component":"IconColumn","name":"featured","label":"Featured","sortable":false,"searchable":false,"toggleable":false,"card":"meta","boolean":true},` +
		`{"component":"TextColumn","name":"published_at","label":"Published at","sortable":false,"searchable":false,"toggleable":true,"toggledHiddenByDefault":true,"format":"since"}]`
	if !equalJSON(t, got, want) {
		t.Errorf("the columns are\n%s\nnot\n%s", got, want)
	}
}

func TestAColumnRefusesAFormatThatItsColumnCantShow(t *testing.T) {
	tests := map[string]struct {
		build func(s *story) *table.Table
		want  string
	}{
		"a date of text": {
			func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Title).Date()) },
			"as a date",
		},
		"yes or no of text": {
			func(s *story) *table.Table { return table.New(table.NewIconColumn(&s.Status).Boolean()) },
			"as yes or no",
		},
		"an icon column without icons": {
			func(s *story) *table.Table { return table.New(table.NewIconColumn(&s.Status)) },
			"shows no icon",
		},
		"a ternary filter of a required text": {
			func(s *story) *table.Table {
				return table.New(table.NewTextColumn(&s.Title)).Filters(table.NewTernaryFilter(&s.Title))
			},
			"neither a bool nor nullable",
		},
		"a poll of a millisecond": {
			func(s *story) *table.Table { return table.New(table.NewTextColumn(&s.Title)).Poll(time.Millisecond) },
			"more often than once a second",
		},
	}
	for name, test := range tests {
		t.Run(name, func(t *testing.T) {
			_, err := bindTable(t, test.build)
			if err == nil || !strings.Contains(err.Error(), test.want) {
				t.Errorf("the error is %v, not one that says %q", err, test.want)
			}
		})
	}
}

func TestFiltersKeepTheRecordsOfTheirValue(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Filters(
			table.NewTernaryFilter(&s.Featured).Default(true),
			table.NewTernaryFilter(&s.PublishedAt),
			table.NewSelectFilter(&s.Words).Options(form.Option("100", "Short"), form.Option("1000", "Long")).Multiple(),
			table.NewSelectFilter(&s.Status).Options(form.Option("draft", "Draft")).EmptyOption(),
			table.NewRelationshipSelectFilter(&s.Writer, "name"),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	featured, published, words, status, author := bound.Filters[0], bound.Filters[1], bound.Filters[2], bound.Filters[3], bound.Filters[4]
	tests := []struct {
		filter bind.Filter
		value  schema.FilterValue
		want   []bind.Constraint
	}{
		{featured, schema.FilterValue{Value: "0"}, []bind.Constraint{{Column: "featured", Op: bind.ConstraintEq, Values: []any{false}}}},
		{featured, schema.FilterValue{Value: "maybe"}, nil},
		{published, schema.FilterValue{Value: "1"}, []bind.Constraint{{Column: "published_at", Op: bind.ConstraintNotNull}}},
		{words, schema.FilterValue{Values: []string{"100", "5", "x"}}, []bind.Constraint{{Column: "words", Op: bind.ConstraintIn, Values: []any{int64(100)}}}},
		{status, schema.FilterValue{Value: "__empty"}, []bind.Constraint{{Column: "status", Op: bind.ConstraintNull}}},
		{author, schema.FilterValue{Value: "4"}, []bind.Constraint{{Column: "writer_id", Op: bind.ConstraintEq, Values: []any{"4"}}}},
	}
	for _, test := range tests {
		if got := test.filter.Constrain(test.value); !reflect.DeepEqual(got, test.want) {
			t.Errorf("the %s filter keeps %+v for %+v, not %+v", test.filter.Name, got, test.value, test.want)
		}
	}
	if featured.Default == nil || featured.Default.Value != "1" {
		t.Errorf("the featured filter's default is %+v", featured.Default)
	}
	if author.Name != "writer" || author.Options == nil {
		t.Errorf("the relationship's filter is %+v", author)
	}

	got, err := json.Marshal(bound.Schema.Filters)
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"component":"TernaryFilter","name":"featured","label":"Featured","default":"1"},` +
		`{"component":"TernaryFilter","name":"published_at","label":"Published at"},` +
		`{"component":"SelectFilter","name":"words","label":"Words","options":{"100":"Short","1000":"Long"},"multiple":true},` +
		`{"component":"SelectFilter","name":"status","label":"Status","options":{"draft":"Draft"},"emptyOption":true},` +
		`{"component":"SelectFilter","name":"writer","label":"Writer","relationship":{"name":"writer","titleAttribute":"name"}}]`
	if !equalJSON(t, got, want) {
		t.Errorf("the filters are\n%s\nnot\n%s", got, want)
	}
}

func TestATableSendsItsTabsSortPollAndEmptyState(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title).Sortable()).
			Searchable(&s.Status).
			Tabs(table.NewTab("all"), table.NewTab("drafts").Icon("pencil").Filter(&s.Status, "draft").BadgeCount()).
			DefaultSort(&s.Title, table.SortDirectionDesc).
			Poll(30*time.Second).
			PageSizes(20, 50).
			CursorPagination().
			EmptyStateHeading("No stories yet")
	})
	if err != nil {
		t.Fatal(err)
	}
	got := bound.Schema
	if *got.PollingInterval != 30000 || *got.EmptyStateHeading != "No stories yet" || got.DefaultSort.Column != "title" || !got.DefaultSort.Descending {
		t.Errorf("the table is %+v", got)
	}
	if len(got.Tabs) != 2 || got.Tabs[0].Label != "All" || got.Tabs[1].BadgeCount == nil {
		t.Errorf("the tabs are %+v", got.Tabs)
	}
	if !reflect.DeepEqual(bound.Tabs[1].Constraints, []bind.Constraint{{Column: "status", Op: bind.ConstraintEq, Values: []any{"draft"}}}) {
		t.Errorf("the drafts tab keeps %+v", bound.Tabs[1].Constraints)
	}
	if !reflect.DeepEqual(bound.Searchable, []string{"status"}) || !bound.Cursor || !reflect.DeepEqual(bound.PageSizes, []int{20, 50}) {
		t.Errorf("the list searches %v, pages by cursor %v, by %v", bound.Searchable, bound.Cursor, bound.PageSizes)
	}
}

package table_test

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type newsroom struct {
	ID            int64    `json:"id"`
	Name          string   `json:"name"`
	WriterID      *int64   `json:"writer_id"`
	Writer        *writer  `json:"writer,omitzero" model:"belongs_to"`
	Stories       []story  `json:"stories,omitzero" model:"has_many"`
	StoriesExists *bool    `json:"stories_exists,omitzero" model:"exists=stories"`
	StoriesSum    *int64   `json:"stories_sum_words,omitzero" model:"sum=stories.words"`
	StoriesAvg    *float64 `json:"stories_avg_words,omitzero" model:"avg=stories.words"`
	StoriesMax    *int     `json:"stories_max_words,omitzero" model:"max=stories.words"`
	StoriesMin    *int     `json:"stories_min_words,omitzero" model:"min=stories.words"`
}

func TestRelationshipColumnsShowTheirRelatedRecordsValues(t *testing.T) {
	probe, n := bind.NewProbe[newsroom]()
	bound, err := table.New(
		table.NewTextColumn(&n.Name),
		table.NewTextColumn(&n.Writer.Name).Sortable().Searchable(),
		table.NewExistsIconColumn(&n.Stories),
		table.NewSumTextColumn(&n.Stories, func(s *story) *int { return &s.Words }),
		table.NewAvgTextColumn(&n.Stories, func(s *story) *int { return &s.Words }),
		table.NewMaxTextColumn(&n.Stories, func(s *story) *int { return &s.Words }),
		table.NewMinTextColumn(&n.Stories, func(s *story) *int { return &s.Words }),
		table.NewComputedTextColumn("shout", func(ctx context.Context, n *newsroom) any {
			return strings.ToUpper(n.Name) + ctx.Value(mark{}).(string)
		}).SortableBy(&n.Name),
	).BindTable(probe, "name")
	if err != nil {
		t.Fatal(err)
	}

	var names []string
	for _, column := range bound.Schema.Columns {
		var name string
		if err := json.Unmarshal(column.Props["name"], &name); err != nil {
			t.Fatal(err)
		}
		names = append(names, name)
	}
	if want := []string{"name", "writer__name", "stories_exists", "stories_sum_words", "stories_avg_words", "stories_max_words", "stories_min_words", "shout"}; !reflect.DeepEqual(names, want) {
		t.Errorf("the columns are %v, not %v", names, want)
	}
	if related := bound.Related["writer__name"]; related.Relation != "writer" || related.Column != "name" || related.ForeignKey != "writer_id" {
		t.Errorf("the writer's column is %+v", related)
	}
	if len(bound.SearchRelated) != 1 || bound.SearchRelated[0].Column != "name" || !containsAll(bound.Sortable, "writer__name", "shout") {
		t.Errorf("the list searches %v and sorts %v", bound.SearchRelated, bound.Sortable)
	}
	if !reflect.DeepEqual(bound.SortBy["shout"], []string{"name"}) {
		t.Errorf("the computed column sorts by %v", bound.SortBy["shout"])
	}

	record := &newsroom{Name: "Desk", StoriesExists: new(true)}
	writer := wire.NewWriter()
	row, err := writer.Attributes(record, []string{"name"})
	if err != nil {
		t.Fatal(err)
	}
	// The column reads the request that the row is written for.
	if err := bound.Row(context.WithValue(t.Context(), mark{}, "!"), writer, record, row); err != nil {
		t.Fatal(err)
	}
	got, err := json.Marshal(row, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}
	want := `{"name":"Desk","shout":"DESK!","stories_avg_words":null,"stories_exists":true,"stories_max_words":null,"stories_min_words":null,"stories_sum_words":0,"writer__name":null}`
	if string(got) != want {
		t.Errorf("the row is\n%s\nnot\n%s", got, want)
	}
}

type mark struct{}

func TestRelationshipColumnsRefuseWhatTheListCantDo(t *testing.T) {
	probe, n := bind.NewProbe[newsroom]()
	for name, build := range map[string]*table.Table{
		"a sorted existence":      table.New(table.NewExistsIconColumn(&n.Stories).Sortable()),
		"a searched sum":          table.New(table.NewSumTextColumn(&n.Stories, func(s *story) *int { return &s.Words }).Searchable()),
		"a total under cursors":   table.New(table.NewSumTextColumn(&n.Stories, func(s *story) *int { return &s.Words }).Sortable()).CursorPaginate(),
		"a searched existence":    table.New(table.NewExistsIconColumn(&n.Stories).Searchable()),
		"a missing column":        table.New(table.NewRelationshipTextColumn(&n.Stories, func(*story) *string { return new(string) })),
		"an unsortable computed":  table.New(table.NewComputedTextColumn("shout", func(context.Context, *newsroom) any { return "" }).Sortable()),
		"a computed of another":   table.New(table.NewComputedTextColumn("shout", func(context.Context, *story) any { return "" })),
		"a related under cursors": table.New(table.NewTextColumn(&n.Writer.Name).Sortable()).CursorPaginate(),
	} {
		if _, err := build.BindTable(probe, ""); err == nil {
			t.Errorf("%s binds", name)
		}
	}
	if _, err := table.New(table.NewAvgTextColumn(&n.Stories, func(s *story) *string { return &s.Title })).BindTable(probe, ""); err == nil ||
		!strings.Contains(err.Error(), "model:\"avg=stories.title\"") {
		t.Errorf("an average with no field fails with %v", err)
	}
}

type (
	anthology struct {
		ID         int64            `json:"id"`
		Stories    []collectedStory `json:"stories,omitzero" model:"belongs_to_many,scope=Kept"`
		StoriesSum *int64           `json:"stories_sum_words,omitzero" model:"sum=stories.words"`
	}
	collectedStory struct {
		story

		Join struct {
			Position int `json:"position"`
		} `json:"join" model:"join"`
	}
)

func TestATotalThroughScopedJoinRowsShowsButDoesntSort(t *testing.T) {
	probe, s := bind.NewProbe[anthology]()
	words := func(s *collectedStory) *int { return &s.Words }
	if _, err := table.New(table.NewSumTextColumn(&s.Stories, words)).BindTable(probe, ""); err != nil {
		t.Errorf("the total fails with %v", err)
	}
	if _, err := table.New(table.NewSumTextColumn(&s.Stories, words).Sortable()).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), "leave Sortable off the stories_sum_words column") {
		t.Errorf("the sorted total fails with %v", err)
	}
}

func TestADateFilterKeepsItsRangeOfDaysInTheRequestsZone(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Filters(
			table.NewDateFilter(&s.PublishedAt).Time(),
			table.NewDateFilter(&s.EmbargoOn).Label("Embargo"),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	hanoi, err := time.LoadLocation("Asia/Ho_Chi_Minh")
	if err != nil {
		t.Fatal(err)
	}
	ctx := localize.WithTimezone(context.Background(), hanoi)
	published, embargo := bound.Filters[0], bound.Filters[1]
	day := func(text string) time.Time {
		at, err := time.ParseInLocation("2006-01-02T15:04:05.999999999", text, hanoi)
		if err != nil {
			t.Fatal(err)
		}
		return at.UTC()
	}
	tests := []struct {
		filter bind.Filter
		value  string
		want   []bind.Constraint
	}{
		{published, "2026-12-01..2026-12-07", []bind.Constraint{{Column: "published_at", Op: bind.ConstraintBetween, Values: []any{day("2026-12-01T00:00:00"), day("2026-12-07T23:59:59.999999")}}}},
		{published, "2026-12-03T09:00..", []bind.Constraint{{Column: "published_at", Op: bind.ConstraintGe, Values: []any{day("2026-12-03T09:00:00")}}}},
		{published, "..2026-12-03T09:00", []bind.Constraint{{Column: "published_at", Op: bind.ConstraintLe, Values: []any{day("2026-12-03T09:00:59.999999")}}}},
		{published, "2026-13-01..", nil},
		{published, "2026-12-01", nil},
		{embargo, "2026-12-01T09:00..", nil},
	}
	for _, test := range tests {
		got, err := test.filter.Constrain(ctx, schema.FilterValue{Value: test.value})
		if err != nil || !reflect.DeepEqual(got, test.want) {
			t.Errorf("the %s filter keeps %+v for %s, not %+v", test.filter.Name, got, test.value, test.want)
		}
	}
	if !strings.Contains(string(mustJSON(t, bound.Schema.Filters)), `"label":"Embargo"`) {
		t.Errorf("the filters are %s", mustJSON(t, bound.Schema.Filters))
	}

	probe, s := bind.NewProbe[story]()
	if _, err := table.New().Filters(table.NewDateFilter(&s.EmbargoOn).Time()).BindTable(probe, ""); err == nil {
		t.Error("a date column's filter takes a time")
	}
	if _, err := table.New().Filters(table.NewDateFilter(&s.Title)).BindTable(probe, ""); err == nil {
		t.Error("a date filter keeps a text column")
	}
}

type span struct {
	Min *int `json:"min"`
	Max *int `json:"max"`
}

type staff struct{}

func (staff) AuthIdentifier() string    { return "1" }
func (staff) AuthPassword() string      { return "" }
func (staff) AuthRememberToken() string { return "" }

func TestAQueryFilterNarrowsTheListByItsFormsInput(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Filters(
			table.NewQueryFilter("mine").Label("My stories").Toggle().
				QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff) (*model.Builder[story], error) {
					return query, nil
				}),
			table.NewFormQueryFilter("words", func(i *span) *form.Form {
				return form.New(form.NewTextInput(&i.Min).Integer().MinValue(1), form.NewTextInput(&i.Max).Integer())
			}).
				QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff, _ *span) (*model.Builder[story], error) {
					return query, nil
				}).
				IndicatorsFunc(func(_ context.Context, i *span) []*table.Indicator {
					var chips []*table.Indicator
					if i.Min != nil {
						chips = append(chips, table.NewIndicator("At least").Removing(&i.Min))
					}
					if i.Max != nil {
						chips = append(chips, table.NewIndicator("At most").Removable())
					}
					return chips
				}),
			table.NewQueryTernaryFilter("long").
				QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff, _ bool) (*model.Builder[story], error) {
					return query, nil
				}),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	mine, words, long := bound.Filters[0], bound.Filters[1], bound.Filters[2]
	tests := []struct {
		filter bind.Filter
		value  schema.FilterValue
		scoped bool
	}{
		{mine, schema.FilterValue{Value: "true"}, true},
		{mine, schema.FilterValue{Value: "1"}, true},
		{mine, schema.FilterValue{Value: "false"}, false},
		{words, schema.FilterValue{Fields: map[string]schema.FilterValue{"min": {Value: "5"}}}, true},
		{words, schema.FilterValue{Fields: map[string]schema.FilterValue{"min": {Value: "0"}}}, false},
		{words, schema.FilterValue{Fields: map[string]schema.FilterValue{"min": {Value: "many"}}}, false},
		{long, schema.FilterValue{Value: "false"}, true},
		{long, schema.FilterValue{Value: "maybe"}, false},
		{long, schema.FilterValue{}, false},
	}
	for _, test := range tests {
		got, err := test.filter.Constrain(context.Background(), test.value)
		if err != nil || (len(got) == 1 && got[0].Op == bind.ConstraintScope) != test.scoped {
			t.Errorf("the %s filter keeps %+v for %+v (%v)", test.filter.Name, got, test.value, err)
		}
	}
	chips, err := words.Indicators(context.Background(), schema.FilterValue{Fields: map[string]schema.FilterValue{"min": {Value: "5"}, "max": {Value: "9"}}})
	if err != nil {
		t.Fatal(err)
	}
	want := `[{"label":"At least","removable":true,"field":"min"},{"label":"At most","removable":true}]`
	if got := mustJSON(t, chips); !equalJSON(t, got, want) {
		t.Errorf("the chips are %s, not %s", got, want)
	}
	values, err := words.FormValues(context.Background(), schema.FilterValue{Fields: map[string]schema.FilterValue{"min": {Value: "05"}, "max": {Value: ""}}})
	if got := mustJSON(t, values); err != nil || !equalJSON(t, got, `{"min":5}`) {
		t.Errorf("the form holds %s (%v)", got, err)
	}
	if values, err := words.FormValues(context.Background(), schema.FilterValue{Fields: map[string]schema.FilterValue{"min": {Value: "0"}}}); err != nil || values != nil {
		t.Errorf("the form holds %v of a value that its rules refuse (%v)", values, err)
	}
	for _, filter := range []bind.Filter{mine, words} {
		if want := []bind.Callback{{Model: reflect.TypeFor[story](), User: reflect.TypeFor[staff]()}}; !slices.Equal(filter.Callbacks, want) {
			t.Errorf("the %s filter's functions take %+v", filter.Name, filter.Callbacks)
		}
	}
	shown := mustJSON(t, bound.Schema.Filters[1])
	if err := halogentest.Validate("schema.schema.json#/$defs/Filter", shown); err != nil {
		t.Errorf("the words filter's schema %s: %v", shown, err)
	}
	var wordsForm struct {
		Components []struct {
			Name string `json:"name"`
		} `json:"components"`
	}
	if err := json.Unmarshal(bound.Schema.Filters[1].Props["form"], &wordsForm, json.RejectUnknownMembers(false)); err != nil || len(wordsForm.Components) != 2 {
		t.Errorf("the words filter's form is %s (%v)", bound.Schema.Filters[1].Props["form"], err)
	}
}

// Its fields hold lists.
type pick struct {
	Stages []string `json:"stages"`
	Topics string   `json:"topics"`
}

func TestAQueryFilterReadsTheListsThatItsFieldsHold(t *testing.T) {
	var got pick
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Filters(
			table.NewFormQueryFilter("picked", func(i *pick) *form.Form {
				return form.New(
					form.NewSelect(&i.Stages).Options(form.Option("draft", "Draft"), form.Option("ready", "Ready")).Multiple(),
					form.NewSeparatedTagsInput(&i.Topics, ","),
				)
			}).
				QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff, i *pick) (*model.Builder[story], error) {
					got = *i
					return query, nil
				}),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	value := schema.FilterValue{Fields: map[string]schema.FilterValue{
		"stages": {Values: []string{"draft", "ready"}},
		"topics": {Values: []string{"go", "rust"}},
	}}
	constraints, err := bound.Filters[0].Constrain(context.Background(), value)
	if err != nil || len(constraints) != 1 || constraints[0].Op != bind.ConstraintScope {
		t.Fatalf("the filter keeps %+v (%v)", constraints, err)
	}
	constraints[0].Scope(auth.WithUser(context.Background(), &staff{}), rows.Of(model.Query[story]()))
	if !slices.Equal(got.Stages, []string{"draft", "ready"}) || got.Topics != "go,rust" {
		t.Errorf("the query reads %+v", got)
	}
}

// A filter's form can't run it.
type widen struct{}

func (widen) Definition(d *action.Definition[span, struct{}]) *action.Definition[span, struct{}] {
	return d
}

func (widen) Authorize(context.Context, *staff, *span) error {
	return nil
}

func (widen) Handle(context.Context, *form.State, *span, *staff, struct{}) (*action.Result, error) {
	return action.None(), nil
}

func TestAFormQueryFilterRefusesAFormThatRunsOnTheServer(t *testing.T) {
	probe, _ := bind.NewProbe[story]()
	withAction := func(i *span) *form.Form {
		return form.New(form.NewTextInput(&i.Min).Integer().SuffixAction(action.NewFormAction(widen{})))
	}
	byInput := func(_ context.Context, q *model.Builder[story], _ *staff, _ *span) (*model.Builder[story], error) {
		return q, nil
	}
	if _, err := table.New().Filters(table.NewFormQueryFilter("words", withAction).QueryFunc(byInput)).BindTable(probe, ""); err == nil {
		t.Error("a form's server action binds")
	}
	if _, err := table.New().Filters(table.NewFormQueryFilter("", func(i *span) *form.Form { return form.New() })).BindTable(probe, ""); err == nil {
		t.Error("a form query filter without a name binds")
	}
}

func TestAFilterMayTakeTheNameTab(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).
			Filters(table.NewQueryFilter("tab").Scope(func(query *model.Builder[story]) *model.Builder[story] { return query })).
			Tabs(table.NewTab("all"))
	})
	if err != nil {
		t.Fatal(err)
	}
	if bound.Filters[0].Name != "tab" || bound.Tabs[0].Name != "all" {
		t.Errorf("the table filters by %s and opens %s", bound.Filters[0].Name, bound.Tabs[0].Name)
	}
	probe, _ := bind.NewProbe[story]()
	narrow := func(query *model.Builder[story]) *model.Builder[story] { return query }
	twice := table.New().Filters(table.NewQueryFilter("words").Scope(narrow), table.NewQueryFilter("words").Scope(narrow))
	if _, err := twice.BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), "the table has two filters named words: keep one") {
		t.Errorf("two filters of one name bind with %v", err)
	}
}

func TestATabKeepsItsConstraintsAndItsQuery(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Tabs(
			table.NewTab("needs_review").Filter(&s.Status, "review").Constraint(&s.WriterID, table.IsNull()),
			table.NewTab("long").Constraint(&s.Words, table.IsAtLeast(1000)).Constraint(&s.Status, table.IsOneOf("draft", "review")),
			table.NewTab("recent").Scope(func(query *model.Builder[story]) *model.Builder[story] { return query }).BadgeCount(),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := bound.Schema.Tabs[0].Label; got != "Needs review" {
		t.Errorf("the tab's label is %q", got)
	}
	tests := []struct {
		tab  bind.Tab
		want []bind.Constraint
	}{
		{bound.Tabs[0], []bind.Constraint{{Column: "status", Op: bind.ConstraintEq, Values: []any{"review"}}, {Column: "writer_id", Op: bind.ConstraintNull}}},
		{bound.Tabs[1], []bind.Constraint{{Column: "words", Op: bind.ConstraintGe, Values: []any{1000}}, {Column: "status", Op: bind.ConstraintIn, Values: []any{"draft", "review"}}}},
	}
	for _, test := range tests {
		if !reflect.DeepEqual(test.tab.Constraints, test.want) {
			t.Errorf("the %s tab keeps %+v, not %+v", test.tab.Name, test.tab.Constraints, test.want)
		}
	}
	if recent := bound.Tabs[2]; len(recent.Constraints) != 1 || recent.Constraints[0].Op != bind.ConstraintScope || len(recent.Callbacks) != 1 {
		t.Errorf("the recent tab keeps %+v", recent)
	}

	probe, _ := bind.NewProbe[story]()
	if _, err := table.New().Tabs(table.NewTab("")).BindTable(probe, ""); err == nil {
		t.Error("a tab with no name binds")
	}
}

func TestATableOpensItsDefaultTabUntilTheQueryNamesAnother(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).
			Tabs(table.NewTab("review").Filter(&s.Status, "review"), table.NewTab("all")).
			DefaultTab("all")
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := bound.Schema.DefaultTab; got == nil || *got != "all" {
		t.Errorf("the table's default tab is %v", got)
	}
	for name, want := range map[string]string{"": "all", "review": "review", "nowhere": "all"} {
		if open, _ := bound.OpenTab(name); open.Name != want {
			t.Errorf("a list on the tab %q opens %s, not %s", name, open.Name, want)
		}
	}

	_, err = bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Tabs(table.NewTab("all")).DefaultTab("drafts")
	})
	if err == nil || !strings.Contains(err.Error(), "the table's DefaultTab names drafts, which isn't one of its tabs") {
		t.Errorf("a default tab that the table hasn't boots with %v", err)
	}
}

func TestATernaryFilterOfAColumnTakesNoQueryFunc(t *testing.T) {
	_, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Filters(table.NewTernaryFilter(&s.Featured).
			QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff, _ bool) (*model.Builder[story], error) {
				return query, nil
			}))
	})
	if err == nil || !strings.Contains(err.Error(), "a ternary filter of a column keeps its values: drop QueryFunc, or name a filter of a query with NewQueryTernaryFilter") {
		t.Errorf("a ternary filter of a column with a QueryFunc boots with %v", err)
	}
}

func TestADefaultPageSizeJoinsTheSizes(t *testing.T) {
	for size, want := range map[int][]int64{25: {5, 15, 25}, 10: {5, 10, 15}} {
		bound, err := bindTable(t, func(s *story) *table.Table {
			return table.New(table.NewTextColumn(&s.Title)).Paginated(5, 15).DefaultPaginationPageOption(size)
		})
		if err != nil {
			t.Fatal(err)
		}
		if bound.PageSizes[0] != size || !slices.Equal(bound.Schema.PaginationPageOptions, want) {
			t.Errorf("a default of %d offers %v, want %v", size, bound.Schema.PaginationPageOptions, want)
		}
	}
}

func TestTwoTabsOfOneNameFailTheBoot(t *testing.T) {
	_, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).
			Tabs(table.NewTab("review").Filter(&s.Status, "review"), table.NewTab("review"))
	})
	if err == nil || !strings.Contains(err.Error(), "the table has two tabs named review: keep one") {
		t.Errorf("two tabs of one name boot with %v", err)
	}
}

func TestTheLabelsOfACatalogReadInEachRequest(t *testing.T) {
	catalog := langtest.Words{"Headline": "Tiêu đề", "Featured": "Nổi bật", "Words": "Số chữ", "At least": "Tối thiểu", "Long reads": "Bài dài"}
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewTextColumn(&s.Title).Label("Headline"),
			table.NewTextColumn(&s.Status).Label("Stage"),
			table.NewIconColumn(&s.Featured).Label("Featured").Boolean(),
		).Filters(
			table.NewTernaryFilter(&s.Featured).Label("Featured"),
			table.NewFormQueryFilter("words", func(i *span) *form.Form {
				return form.New(form.NewTextInput(&i.Min).Label("At least").Integer())
			}).
				Label(i18n.LabelOf("Words")).
				QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff, _ *span) (*model.Builder[story], error) {
					return query, nil
				}),
		).Tabs(
			table.NewTab("all"),
			table.NewTab("long").Label("Long reads").Constraint(&s.Words, table.IsAtLeast(1000)),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	columnLabel := func(table schema.Table, i int) string {
		var label string
		if err := json.Unmarshal(table.Columns[i].Props["label"], &label); err != nil {
			t.Fatal(err)
		}
		return label
	}
	formLabel := func(table schema.Table) string {
		var form struct {
			Components []struct {
				Label string `json:"label"`
			} `json:"components"`
		}
		if err := json.Unmarshal(table.Filters[1].Props["form"], &form, json.RejectUnknownMembers(false)); err != nil {
			t.Fatal(err)
		}
		return form.Components[0].Label
	}
	at := bound.Schema
	if got := []string{columnLabel(at, 0), columnLabel(at, 2), at.Filters[0].Label, at.Filters[1].Label, formLabel(at), at.Tabs[1].Label}; !slices.Equal(got, []string{"Headline", "Featured", "Featured", "Words", "At least", "Long reads"}) {
		t.Errorf("the labels at boot are %q", got)
	}
	// The tab of all has none.
	if len(bound.Adjustments) != 6 {
		t.Errorf("the table adjusts %d of its parts for each request", len(bound.Adjustments))
	}

	vi, err := bind.AdjustTable(catalog.In(t, "vi"), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	if got := []string{columnLabel(vi, 0), columnLabel(vi, 1), columnLabel(vi, 2), vi.Filters[0].Label, vi.Filters[1].Label, formLabel(vi), vi.Tabs[0].Label, vi.Tabs[1].Label}; !slices.Equal(got, []string{"Tiêu đề", "Stage", "Nổi bật", "Nổi bật", "Số chữ", "Tối thiểu", "All", "Bài dài"}) {
		t.Errorf("the labels in vi are %q", got)
	}
	en, err := bind.AdjustTable(context.Background(), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	if got := []string{columnLabel(bound.Schema, 0), columnLabel(en, 0), bound.Schema.Filters[0].Label, formLabel(bound.Schema), bound.Schema.Tabs[1].Label}; !slices.Equal(got, []string{"Headline", "Headline", "Featured", "At least", "Long reads"}) {
		t.Errorf("a request in vi changed the table as it was bound, or another's labels: %q", got)
	}
}

type stage string

const (
	stageDraft  stage = "draft"
	stageReview stage = "review"
)

var stages = langtest.Words{"Draft": "Bản nháp", "In review": "Đang duyệt"}

func (s stage) Label() i18n.Label {
	return i18n.LabelOf(map[stage]string{stageDraft: "Draft", stageReview: "In review"}[s])
}

func TestAnEnumsLabelsFromACatalogReadInEachRequest(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewTextColumn(&s.Status).Badge().Labels(
				table.ValueLabel(stageDraft, stageDraft.Label()),
				table.ValueLabel(stageReview, stageReview.Label()),
				table.ValueLabel("published", "Live"),
			),
		).Filters(table.NewSelectFilter(&s.Status).EnumOptions(stageDraft, stageReview))
	})
	if err != nil {
		t.Fatal(err)
	}
	shown := func(at schema.Table) []string {
		var labels []schema.ValueLabel
		if err := json.Unmarshal(at.Columns[0].Props["labels"], &labels); err != nil {
			t.Fatal(err)
		}
		var options schema.FilterOptions
		if err := json.Unmarshal(at.Filters[0].Props["options"], &options); err != nil {
			t.Fatal(err)
		}
		var words []string
		for _, label := range labels {
			words = append(words, label.Label)
		}
		for _, option := range options {
			words = append(words, option.Value+": "+option.Label)
		}
		return words
	}
	inLocale := func(locale string) []string {
		adjusted, err := bind.AdjustTable(stages.In(t, locale), bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		return shown(adjusted)
	}
	english := []string{"Draft", "In review", "Live", "draft: Draft", "review: In review"}
	if got := shown(bound.Schema); !slices.Equal(got, english) {
		t.Errorf("the labels at boot are %q", got)
	}
	if got := inLocale("vi"); !slices.Equal(got, []string{"Bản nháp", "Đang duyệt", "Live", "draft: Bản nháp", "review: Đang duyệt"}) {
		t.Errorf("the labels in vi are %q", got)
	}
	if got := inLocale("en"); !slices.Equal(got, english) {
		t.Errorf("the labels in en are %q", got)
	}
	if got := shown(bound.Schema); !slices.Equal(got, english) {
		t.Errorf("a request in vi changed the table as it was bound: %q", got)
	}
}

func TestTheInverseOfAComparisonWithAValueKeepsTheRecordsWithoutOne(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Filters(
			table.NewQueryBuilder().Constraints(
				table.NewTextConstraint(&s.Title),
				table.NewNumberConstraint(&s.Fee),
				table.NewDateConstraint(&s.EmbargoOn),
				table.NewBooleanConstraint(&s.Featured),
				table.NewSelectConstraint(&s.Status).Options(form.Option("draft", "Draft")),
			),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	for _, rule := range []struct {
		column, operator, value string
		op                      bind.ConstraintOp
		keepsNull               bool
	}{
		{"title", "contains", "a", bind.ConstraintNotLike, true},
		{"title", "starts_with", "a", bind.ConstraintNotLike, true},
		{"title", "ends_with", "a", bind.ConstraintNotLike, true},
		{"title", "equals", "a", bind.ConstraintNe, true},
		{"fee", "equals", "2", bind.ConstraintNe, true},
		{"status", "is", "draft", bind.ConstraintNotIn, true},
		{"fee", "is_min", "2", bind.ConstraintLt, false},
		{"embargo_on", "is_date", "2026-01-31", bind.ConstraintNotBetween, false},
		{"featured", "is_true", "", bind.ConstraintEq, false},
	} {
		constraints, err := bound.Filters[0].Constrain(t.Context(), schema.FilterValue{Fields: map[string]schema.FilterValue{"0": {Fields: map[string]schema.FilterValue{
			"constraint": {Value: rule.column}, "operator": {Value: rule.operator + ".inverse"}, "value": {Value: rule.value},
		}}}})
		if err != nil || len(constraints) != 1 {
			t.Fatalf("%s %s keeps %+v (%v)", rule.column, rule.operator, constraints, err)
		}
		kept := constraints[0]
		if rule.keepsNull {
			if kept.Op != bind.ConstraintAny || len(kept.Groups) != 2 || !reflect.DeepEqual(kept.Groups[0], []bind.Constraint{{Column: rule.column, Op: bind.ConstraintNull}}) {
				t.Errorf("%s %s leaves out the records without a value: %+v", rule.column, rule.operator, kept)
				continue
			}
			kept = kept.Groups[1][0]
		}
		if kept.Column != rule.column || kept.Op != rule.op {
			t.Errorf("%s %s keeps %+v", rule.column, rule.operator, kept)
		}
	}
}

func TestASelectConstraintsOptionsFromACatalogReadInEachRequest(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Filters(
			table.NewQueryBuilder().Constraints(
				table.NewSelectConstraint(&s.Status).EnumOptions(stageDraft),
				table.NewSelectConstraint(&s.Title).Options(form.Option("review", stageReview.Label()), form.Option("live", "Live")),
			),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	options := func(locale string) []string {
		adjusted, err := bind.AdjustTable(stages.In(t, locale), bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		var constraints []schema.QueryConstraint
		if err := json.Unmarshal(adjusted.Filters[0].Props["constraints"], &constraints); err != nil {
			t.Fatal(err)
		}
		var words []string
		for _, constraint := range constraints {
			for _, option := range constraint.Options {
				words = append(words, option.Value+": "+option.Label)
			}
		}
		return words
	}
	if got := options("vi"); !slices.Equal(got, []string{"draft: Bản nháp", "review: Đang duyệt", "live: Live"}) {
		t.Errorf("the options in vi are %q", got)
	}
	if got := options("en"); !slices.Equal(got, []string{"draft: Draft", "review: In review", "live: Live"}) {
		t.Errorf("the options in en are %q", got)
	}
}

func TestTheWordsInsideAColumnAndAFilterReadInEachRequest(t *testing.T) {
	catalog := langtest.Words{"Cover": "Ảnh bìa", "In total": "Tổng cộng", "Headline": "Tiêu đề", "Writer": "Tác giả", "Who wrote it.": "Ai đã viết."}
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewImageColumn(&s.Title).Alt("Cover"),
			table.NewTextColumn(&s.Words).Summarize(table.NewSum().Label("In total"), table.NewAverage().Label("Mean"), table.NewRange()),
		).Filters(
			table.NewQueryBuilder().Constraints(
				table.NewTextConstraint(&s.Title).Label("Headline"),
				table.NewTextConstraint(&s.Status),
				table.NewRelationshipConstraint(&s.Writer).Label("Writer"),
			),
		).FiltersFormSchema(table.NewFiltersSection("Story").Description("Who wrote it.").Filters("builder"))
	})
	if err != nil {
		t.Fatal(err)
	}
	shown := func(locale string) []string {
		adjusted, err := bind.AdjustTable(catalog.In(t, locale), bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		var alt string
		var summaries []schema.Summarizer
		var constraints []schema.QueryConstraint
		for _, prop := range []struct {
			data jsontext.Value
			into any
		}{
			{adjusted.Columns[0].Props["alt"], &alt},
			{adjusted.Columns[1].Props["summarizers"], &summaries},
			{adjusted.Filters[0].Props["constraints"], &constraints},
		} {
			if err := json.Unmarshal(prop.data, prop.into); err != nil {
				t.Fatal(err)
			}
		}
		if summaries[2].Label != nil {
			t.Errorf("the range in %s is labelled %q", locale, *summaries[2].Label)
		}

		return []string{
			alt, *summaries[0].Label, *summaries[1].Label,
			constraints[0].Label, constraints[1].Label, constraints[2].Label,
			*adjusted.FiltersFormSchema[0].Description,
		}
	}
	if got := shown("vi"); !slices.Equal(got, []string{"Ảnh bìa", "Tổng cộng", "Mean", "Tiêu đề", "Status", "Tác giả", "Ai đã viết."}) {
		t.Errorf("the words in vi are %q", got)
	}
	if got := shown("en"); !slices.Equal(got, []string{"Cover", "In total", "Mean", "Headline", "Status", "Writer", "Who wrote it."}) {
		t.Errorf("a request in vi changed the words of one in en: %q", got)
	}
}

func TestAListPagesAsItsTableSays(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).
			Paginated(25, 10, 25).
			DefaultPaginationPageOption(10).
			AllPaginationPageOption().
			MaxSelectableRecords(100).
			ExtremePaginationLinks().
			SelectCurrentPageOnly().
			WithoutCreateAnother()
	})
	if err != nil {
		t.Fatal(err)
	}
	got := mustJSON(t, map[string]any{
		"options":       bound.Schema.PaginationPageOptions,
		"all":           bound.Schema.AllPaginationPageOption,
		"extreme":       bound.Schema.ExtremePaginationLinks,
		"current":       bound.Schema.SelectCurrentPageOnly,
		"createAnother": bound.Schema.CreateAnother,
	})
	want := `{"all":true,"createAnother":null,"current":true,"extreme":true,"options":[25,10,100]}`
	if !equalJSON(t, got, want) {
		t.Errorf("the table pages as %s, not %s", got, want)
	}
	if !reflect.DeepEqual(bound.PageSizes, []int{10, 25, 100}) {
		t.Errorf("the list's page sizes are %v", bound.PageSizes)
	}

	probe, s := bind.NewProbe[story]()
	for name, build := range map[string]*table.Table{
		"no page size":             table.New(table.NewTextColumn(&s.Title)).Paginated(),
		"a default past it":        table.New(table.NewTextColumn(&s.Title)).Paginated(10).DefaultPaginationPageOption(50).MaxSelectableRecords(20),
		"a negative default":       table.New(table.NewTextColumn(&s.Title)).DefaultPaginationPageOption(-1),
		"pages past its selection": table.New(table.NewTextColumn(&s.Title)).Paginated(10, 50).MaxSelectableRecords(20),
	} {
		if _, err := build.BindTable(probe, ""); err == nil {
			t.Errorf("a table with %s binds", name)
		}
	}
	simple, err := table.New(table.NewTextColumn(&s.Title)).SimplePaginate().BindTable(probe, "")
	if err != nil || !simple.Simple || simple.Cursor {
		t.Errorf("a simple table pages simply %v, by cursor %v (%v)", simple.Simple, simple.Cursor, err)
	}
}

func mustJSON(t *testing.T, value any) []byte {
	t.Helper()
	encoded, err := json.Marshal(value, json.Deterministic(true))
	if err != nil {
		t.Fatal(err)
	}

	return encoded
}

func containsAll(values []string, want ...string) bool {
	for _, value := range want {
		found := false
		for _, have := range values {
			found = found || have == value
		}
		if !found {
			return false
		}
	}

	return true
}

func TestADateFilterOpensOnANamedRange(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Filters(table.NewDateFilter(&s.PublishedAt).Default(schema.DateRangeLast7Days))
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := string(mustJSON(t, bound.Schema.Filters)); !strings.Contains(got, `"default":"last_7_days"`) {
		t.Errorf("the filters are %s", got)
	}
	probe, s := bind.NewProbe[story]()
	if _, err := table.New().Filters(table.NewDateFilter(&s.PublishedAt).Default("last_9_days")).BindTable(probe, ""); err == nil {
		t.Error("a filter opens on a range that the contract lacks")
	}
}

func TestADateFilterOfAQueryComparesTheChosenPeriod(t *testing.T) {
	var ends []*time.Time
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Filters(
			table.NewQueryDateFilter("embargo").Time().
				QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff, period table.ChosenPeriod) (*model.Builder[story], error) {
					ends = []*time.Time{period.First(), period.Last()}
					return period.Filter(period.Filter(query, "published_at"), "embargo_on"), nil
				}),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	hanoi, err := time.LoadLocation("Asia/Ho_Chi_Minh")
	if err != nil {
		t.Fatal(err)
	}
	client := laraveltest.New(t, laravel.Options{})
	ctx := localize.WithTimezone(auth.WithUser(client.Context(), &staff{}), hanoi)
	for _, value := range []string{"", "..", "soon"} {
		if kept, err := bound.Filters[0].Constrain(ctx, schema.FilterValue{Value: value}); err != nil || kept != nil {
			t.Errorf("the filter keeps %+v for %q (%v)", kept, value, err)
		}
	}
	kept, err := bound.Filters[0].Constrain(ctx, schema.FilterValue{Value: "2026-12-01..2026-12-07T09:00"})
	if err != nil || len(kept) != 1 {
		t.Fatalf("the filter keeps %+v, %v", kept, err)
	}
	query := rows.Builder[story](bind.Constrain(ctx, rows.ModelOf[story]().Query(), kept))
	_, values, err := query.ToSQL(ctx)
	if err != nil {
		t.Fatal(err)
	}
	from, until := time.Date(2026, 11, 30, 17, 0, 0, 0, time.UTC), time.Date(2026, 12, 7, 2, 0, 59, 999999000, time.UTC)
	want := []any{from, until, date.Date{Year: 2026, Month: time.December, Day: 1}, date.Date{Year: 2026, Month: time.December, Day: 7}}
	if !reflect.DeepEqual(values, want) {
		t.Errorf("the query binds %v, not %v", values, want)
	}
	if len(ends) != 2 || !ends[0].Equal(from) || !ends[1].Equal(until) {
		t.Errorf("the period's ends are %v", ends)
	}

	probe, s := bind.NewProbe[story]()
	ofColumn := table.NewDateFilter(&s.PublishedAt).QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff, _ table.ChosenPeriod) (*model.Builder[story], error) {
		return query, nil
	})
	if _, err := table.New().Filters(ofColumn).BindTable(probe, ""); err == nil || !strings.Contains(err.Error(), "drop QueryFunc, or name a filter of a query with NewQueryDateFilter") {
		t.Errorf("a date filter of a column takes a query: %v", err)
	}
}

func TestAWeekStartsOnTheDayOfTheFormattingLocale(t *testing.T) {
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(table.NewTextColumn(&s.Title)).Filters(table.NewDateFilter(&s.PublishedAt))
	})
	if err != nil {
		t.Fatal(err)
	}
	client := laraveltest.New(t, laravel.Options{})
	for locale, want := range map[string]time.Weekday{"en": time.Sunday, "vi": time.Monday, "ar-EG": time.Saturday, "en-GB-u-fw-sun": time.Sunday} {
		ctx := localize.WithFormattingLocale(client.Context(), locale)
		constraints, err := bound.Filters[0].Constrain(ctx, schema.FilterValue{Value: "this_week"})
		if err != nil || len(constraints) != 1 {
			t.Fatalf("%s keeps %+v, %v", locale, constraints, err)
		}
		if first := constraints[0].Values[0].(time.Time).UTC(); first.Weekday() != want {
			t.Errorf("a week in %s starts on %s, not %s", locale, first.Weekday(), want)
		}
	}
}

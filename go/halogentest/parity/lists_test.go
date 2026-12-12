package parity

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"testing"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"tables/filter-layouts": filterLayouts,
		"tables/filter-forms":   filterForms,
		"tables/table-layout":   tableLayout,
		"tables/table-chrome":   tableChrome,
		"tables/table-cards":    tableCards,
		"tables/table-options":  tableOptions,
		"tables/saved-views":    savedViews,
		"tables/reordering":     reordering,
		"tables/table-query":    tableQuery,
		"tables/summaries":      summaries,
	})
}

// statuses are the options of the posts' status.
var statuses = []schema.SelectOption{{Value: "draft", Label: "Draft"}, {Value: "published", Label: "Published"}}

func filterLayouts(t testing.TB) []any {
	filtered := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Filters(
			table.NewSelectFilter(&p.Status).Options(statuses...).Multiple(),
			table.NewDateFilter(&p.PublishedAt).Time(),
		)
	}

	return []any{
		listCase(t, "filters above the table in three columns, one taking times",
			func(p *post) *table.Table {
				return filtered(p).FiltersLayout(schema.FiltersLayoutAboveContent).FiltersFormColumns(3)
			}, posts,
			roleNamed("group", "table.filters.label"), role("combobox", "Status"), role("group", "Published at"),
		),
		listCase(t, "a dropdown of filters in two columns",
			func(p *post) *table.Table {
				return filtered(p).FiltersLayout(schema.FiltersLayoutDropdown).FiltersFormColumns(2)
			}, posts,
			roleNamed("button", "table.filters.label"),
		),
	}
}

// readingTime is the input of the posts' reading time filter.
type readingTime struct {
	Min *int64 `json:"min"`
	Max *int64 `json:"max"`
}

func filterForms(t testing.TB) []any {
	status := func(p *post) *table.SelectFilter {
		return table.NewSelectFilter(&p.Status).Options(statuses...).AlwaysVisible()
	}

	return []any{
		listCase(t, "a query builder in a collapsible sidebar, in a section, that waits for Apply",
			func(p *post) *table.Table {
				return table.New(table.NewTextColumn(&p.Title)).
					Filters(
						status(p),
						table.NewTernaryFilter(&p.Featured),
						table.NewQueryBuilder().Label("Segment").AlwaysVisible().Constraints(
							table.NewTextConstraint(&p.Title),
							table.NewSelectConstraint(&p.Status).Options(statuses...),
						),
					).
					FiltersLayout(schema.FiltersLayoutBeforeContentCollapsible).
					DeferFilters().
					FiltersFormSchema(table.NewFiltersSection("Rules").Description("Posts that match every rule.").Collapsible().Filters("builder"))
			}, posts,
			roleNamed("complementary", "table.filters.label"),
			roleNamed("button", "table.filters.hide"),
			role("combobox", "Status"),
			roleNamed("button", "table.filters.add"),
			role("button", "Rules"),
			roleNamed("button", "table.filters.query_builder.add_rule"),
			roleNamed("button", "table.filters.apply"),
		),
		listCase(t, "a custom filter's form in a grid of its own, below the table",
			func(p *post) *table.Table {
				return table.New(table.NewTextColumn(&p.Title)).
					Filters(
						table.NewTernaryFilter(&p.Featured),
						table.NewQueryFilter("reading_time").Label("Reading time").Schema(func(i *readingTime) *form.Form {
							return form.New(
								form.NewTextInput(&i.Min).Label("From").Integer(),
								form.NewTextInput(&i.Max).Label("To").Integer(),
							).Columns(2)
						}),
					).
					FiltersLayout(schema.FiltersLayoutBelowContent).
					FiltersFormSchema(table.NewFiltersGrid(1).Filters("reading_time"))
			}, posts,
			roleNamed("group", "table.filters.label"),
			role("group", "Reading time"),
			role("spinbutton", "From"),
			role("spinbutton", "To"),
		),
		listCase(t, "filters in a modal of their own width",
			func(p *post) *table.Table {
				return table.New(table.NewTextColumn(&p.Title)).
					Filters(status(p), table.NewTernaryFilter(&p.Featured)).
					FiltersLayout(schema.FiltersLayoutModal).
					FiltersFormWidth(schema.WidthXL).
					FiltersFormMaxHeight("24rem")
			}, posts,
			roleNamed("button", "table.filters.label"),
		),
	}
}

func tableLayout(t testing.TB) []any {
	toggled := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Status).Toggleable())
	}

	return []any{
		clicking(listCase(t, "a selectable list without bulk actions, comfortable, which forgets its query",
			func(p *post) *table.Table {
				return toggled(p).Selectable().Density(schema.TableDensityComfortable).WithoutQueryPersistence()
			}, posts,
			roleNamed("checkbox", "table.selection.select_page"),
			roleNamed("button", "table.columns"),
		), roleNamed("button", "table.view")),
		clicking(listCase(t, "a column manager in a modal of two columns",
			func(p *post) *table.Table {
				return toggled(p).ColumnManagerLayout(schema.ColumnManagerLayoutModal).ColumnManagerColumns(2)
			}, posts,
			map[string]any{"role": "dialog"}, roleNamed("button", "table.layout.apply"),
		), roleNamed("button", "table.view"), roleNamed("button", "table.columns")),
		listCase(t, "a list without a column to toggle, which shows no column manager",
			func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }, posts,
			role("columnheader", "Title"),
		),
	}
}

// placedCase is a case of a table whose row and toolbar actions place sets
// on the posts' resource, with what build declares beside them.
func placedCase(t testing.TB, name string, build func(p *post) *table.Table, place func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff], records jsontext.Value, expect ...any) map[string]any {
	t.Helper()
	resource := place(halogen.NewResource[post, staff]().Policy(allowAll[post]()).Table(build))
	if err := resource.Boot(); err != nil {
		t.Fatal(err)
	}
	listed := listCase(t, name, build, records, expect...)
	shown := listed["resource"].(schema.Resource)
	built := declared(t, resource)
	shown.Table.RecordActions, shown.Table.ToolbarActions = built.Table.RecordActions, built.Table.ToolbarActions
	listed["resource"] = shown

	return listed
}

func tableChrome(t testing.TB) []any {
	positioned := func(position schema.RecordActionsPosition) func(p *post) *table.Table {
		return func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Status)).RecordActionsPosition(position)
		}
	}
	place := func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
		return r.RecordActions(action.NewEditAction()).ToolbarActions(action.NewDeleteBulkAction())
	}

	return []any{
		clicking(placedCase(t, "row actions before the checkboxes, with a row selected",
			positioned(schema.RecordActionsPositionBeforeCells), place, posts,
			roleNamed("button", "table.selection.delete"),
			roleNamed("button", "table.actions.open"),
			role("columnheader", "Title"),
		), roleNamed("checkbox", "table.selection.select_row")),
		placedCase(t, "row actions between the checkboxes and the columns",
			positioned(schema.RecordActionsPositionBeforeColumns), place, posts,
			roleNamed("checkbox", "table.selection.select_page"),
			roleNamed("button", "table.actions.open"),
			role("columnheader", "Status"),
		),
	}
}

func tableCards(t testing.TB) []any {
	cards := func(p *post) *table.Table {
		return table.New().
			ColumnsLayout(
				table.NewSplit(
					table.NewStack(table.NewTextColumn(&p.Title).Sortable(), table.NewTextColumn(&p.Status)),
					table.NewTextColumn(&p.ReadingTime).Suffix(" min").Grow(),
				).From(schema.ContainerSizeSM),
				table.NewPanel(table.NewTextColumn(&p.Excerpt)).Collapsed(),
			).
			ContentGrid(2)
	}
	var records []jsontext.Value
	if err := json.Unmarshal(posts, &records); err != nil {
		t.Fatal(err)
	}
	first, err := json.Marshal(records[:1])
	if err != nil {
		t.Fatal(err)
	}

	return []any{
		clicking(listCase(t, "a columns layout in a grid of cards, with a collapsed panel", cards, posts,
			role("list", "Posts"),
			text("Rust in production"),
			roleNamed("button", "table.panel.show"),
			roleNamed("combobox", "table.sort.label"),
		), roleNamed("button", "table.view")),
		clicking(listCase(t, "a card's panel, expanded", cards, first,
			roleNamed("button", "table.panel.hide"),
			text("What a year of Rust services taught us."),
		), roleNamed("button", "table.panel.show")),
	}
}

func tableOptions(t testing.TB) []any {
	grouped := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).
			ColumnGroup(table.NewColumnGroup("Publishing",
				table.NewIconColumn(&p.Published).Boolean(),
				table.NewTextColumn(&p.Status).Action[Archive](),
			).WrapHeader()).
			Heading("Moderation queue").
			Description("What waits for an editor.").
			Striped().
			ColumnBorders()
	}
	var colored []map[string]any
	if err := json.Unmarshal(posts, &colored); err != nil {
		t.Fatal(err)
	}
	colored[1]["$color"] = "danger"
	tinted, err := json.Marshal(colored)
	if err != nil {
		t.Fatal(err)
	}

	return []any{
		placedCase(t, "a heading, a group over columns, stripes, borders, a tinted row and a value that runs an action",
			grouped,
			func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
				return r.RecordActions(action.NewRecordAction(Archive{})).ToolbarActions()
			}, tinted,
			role("heading", "Moderation queue"),
			text("What waits for an editor."),
			role("columnheader", "Publishing"),
			role("button", "published: Archive"),
		),
		listCase(t, "rows that expand",
			func(p *post) *table.Table {
				return table.New(table.NewTextColumn(&p.Title)).
					RecordClick(schema.RecordClickExpand).
					Expand(entries.New(entries.NewTextEntry(&p.Excerpt).Label("Excerpt"))).
					ExpandSingle()
			}, posts,
			role("button", "Show more of Rust in production"),
			role("button", "Show more of Draft: async traits"),
		),
	}
}

func savedViews(t testing.TB) []any {
	listed := listCase(t, "a Views menu with the user's own default view and one that the team shares",
		func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Status).Sortable())
		}, posts,
		role("menuitemradio", "Drafts to edit"),
		role("menuitemradio", "This week's tutorials"),
		roleNamed("menuitem", "table.views.save"),
	)

	return []any{
		clicking(withProps(listed, map[string]any{"savedViews": schema.SavedViews{
			Views: []schema.SavedView{
				{ID: "01JE0000000000000000000001", Name: "Drafts to edit", State: schema.TableState{Query: "filter%5Bstatus%5D=draft"}, IsOwn: true},
				{ID: "01JE0000000000000000000002", Name: "This week's tutorials", State: schema.TableState{Query: "sort=-title"}, Shared: true},
			},
		}}), roleNamed("button", "table.view"), roleNamed("button", "table.views.label")),
	}
}

func reordering(t testing.TB) []any {
	build := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).WithoutPagination().DefaultSort(&p.Position, table.SortDirectionAsc).Reorderable(&p.Position)
	}
	enable := roleNamed("button", "table.reorder.enable")
	return []any{
		listCase(t, "a list whose records the user puts in order, by the button that lets them", build, posts, enable, role("columnheader", "Title")),
		clicking(listCase(t, "the rows that move by their handles, which the button turns on", build, posts,
			roleNamed("button", "table.reorder.disable"), roleNamedWith("button", "forms.fields.sortable.handle", map[string]any{"label": "Rust in production"})), enable),
	}
}

func tableQuery(t testing.TB) []any {
	grouped := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title).Sortable(), table.NewTextColumn(&p.Status).Sortable()).Groups(table.NewGroup(&p.Status).Label("Status").Collapsible())
	}
	groups := []schema.RecordGroup{
		{Key: new("published"), Title: new("Published"), Count: 1},
		{Key: new("draft"), Title: new("Draft"), Start: 1, Count: 1},
	}
	sorted := listCase(t, "a list grouped by status under collapsible group rows, sorted by two columns in turn", grouped, posts,
		role("button", "Published"), role("button", "Draft"), roleNamed("combobox", "table.group.label"), role("columnheader", "Title"), text("Rust in production"))
	collapsed := listCase(t, "a group row that collapses its records", grouped, posts, role("button", "Draft"), text("Draft: async traits"))
	tabs := listCase(t, "tabs whose badges take their colors, opening on the default tab", func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Tabs(table.NewTab("all").Label("All"),
			table.NewTab("drafts").Label("Drafts").Filter(&p.Status, "draft").BadgeCount().BadgeColor(schema.ColorWarning)).DefaultTab("drafts")
	}, posts, role("tab", "All"), map[string]any{"role": "tab"}, text("7"))
	return []any{
		clicking(withProps(sorted, map[string]any{"groups": groups, "query": map[string]any{
			"group": schema.SortLevel{Name: "status", Descending: true}, "sort": []schema.SortLevel{{Name: "status"}, {Name: "title", Descending: true}},
		}}), roleNamed("button", "table.view")),
		clicking(withProps(collapsed, map[string]any{"groups": groups, "query": map[string]any{"group": schema.SortLevel{Name: "status"}}}), role("button", "Published")),
		withProps(tabs, map[string]any{"tabCounts": map[string]int{"drafts": 7}}),
		listCase(t, "a search that names its columns, beside a column's search of its own", func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title).Searchable(), table.NewTextColumn(&p.Status).SearchableIndividually()).SearchDebounce(250 * time.Millisecond)
		}, posts, roleNamed("textbox", "table.search"), roleNamedWith("textbox", "table.search_column", map[string]any{"label": "Status"})),
	}
}

func summaries(t testing.TB) []any {
	footer := listCase(t, "a footer that sums and averages the page's fees apart from all the records', and ranges their reading times", func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title),
			table.NewTextColumn(&p.Fee).Money("USD").Summarize(table.NewSum().Label("Total fees"), table.NewAverage()),
			table.NewTextColumn(&p.ReadingTime).Numeric(0).Suffix(" min").Summarize(table.NewRange()))
	}, posts, roleNamed("rowheader", "table.summary.page"), roleNamedWith("rowheader", "table.summary.all", map[string]any{"label": "posts"}),
		text("Total fees"), text("$3,750.50"), text("$1,875.25"), text("7 min to 12 min"))
	grouped := listCase(t, "a group's row of summaries under its records, over all of the group's records", func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Fee).Money("USD").Summarize(table.NewSum())).Groups(table.NewGroup(&p.Status).Label("Status"))
	}, posts, role("rowheader", "Published"), role("rowheader", "Draft"), text("$0.00"))
	return []any{
		withProps(footer, map[string]any{"summaries": map[string]any{
			"page": map[string]any{"fee": map[string]float64{"sum": 1250.5, "average": 1250.5}, "reading_time": map[string]any{"range": map[string]int{"min": 7, "max": 7}}},
			"all":  map[string]any{"fee": map[string]float64{"sum": 3750.5, "average": 1875.25}, "reading_time": map[string]any{"range": map[string]int{"min": 7, "max": 12}}},
		}}),
		withProps(grouped, map[string]any{
			"query": map[string]any{"group": schema.SortLevel{Name: "status", Descending: true}},
			"groups": []schema.RecordGroup{
				{Key: new("published"), Title: new("Published"), Count: 1, Summaries: map[string]jsontext.Value{"fee": jsontext.Value(`{"sum":1250.5}`)}},
				{Key: new("draft"), Title: new("Draft"), Start: 1, Count: 1, Summaries: map[string]jsontext.Value{"fee": jsontext.Value(`{"sum":0}`)}},
			},
			"summaries": map[string]any{"all": map[string]any{"fee": map[string]float64{"sum": 1250.5}}},
		}),
	}
}

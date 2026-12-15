package parity

import (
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
		"v1/filter-layouts.json": filterLayouts,
		"v1/filter-forms.json":   filterForms,
		"v1/table-layout.json":   tableLayout,
		"v1/table-chrome.json":   tableChrome,
		"v1/table-cards.json":    tableCards,
		"v1/table-options.json":  tableOptions,
		"v1/saved-views.json":    savedViews,
		"v1/reordering.json":     reordering,
		"v1/table-query.json":    tableQuery,
		"v1/summaries.json":      summaries,
	})
}

// statuses are the options of the posts' status.
var statuses = []schema.SelectOption{{Value: "draft", Label: "Draft"}, {Value: "published", Label: "Published"}}

func filterLayouts(t testing.TB) []halogentest.Parts {
	filtered := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Filters(
			table.NewSelectFilter(&p.Status).Options(statuses...).Multiple(),
			table.NewDateFilter(&p.PublishedAt).Time(),
		)
	}

	return []halogentest.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return filtered(p).FiltersLayout(schema.FiltersLayoutAboveContent).FiltersFormColumns(3)
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return filtered(p).FiltersLayout(schema.FiltersLayoutDropdown).FiltersFormColumns(2)
		}))},
	}
}

// readingTime is the input of the posts' reading time filter.
type readingTime struct {
	Min *int64 `json:"min"`
	Max *int64 `json:"max"`
}

func filterForms(t testing.TB) []halogentest.Parts {
	status := func(p *post) *table.SelectFilter {
		return table.NewSelectFilter(&p.Status).Options(statuses...).AlwaysVisible()
	}

	return []halogentest.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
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
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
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
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).
				Filters(status(p), table.NewTernaryFilter(&p.Featured)).
				FiltersLayout(schema.FiltersLayoutModal).
				FiltersFormWidth(schema.WidthXL).
				FiltersFormMaxHeight("24rem")
		}))},
	}
}

func tableLayout(t testing.TB) []halogentest.Parts {
	toggled := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Status).Toggleable())
	}

	return []halogentest.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return toggled(p).Selectable().Density(schema.TableDensityComfortable).WithoutQueryPersistence()
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return toggled(p).ColumnManagerLayout(schema.ColumnManagerLayoutModal).ColumnManagerColumns(2)
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }))},
	}
}

// placedOf returns the posts' resource with the table that build declares
// and the row and toolbar actions that place sets on it.
func placedOf(t testing.TB, build func(p *post) *table.Table, place func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff]) schema.Resource {
	t.Helper()
	built := halogentest.ResourceSchema(t, t.Context(), place(halogen.NewResource[post, staff]().Policy(allowAll[post]()).Table(build)))
	shown := listOf(t, build)
	shown.Table.RecordActions, shown.Table.ToolbarActions = built.Table.RecordActions, built.Table.ToolbarActions

	return shown
}

func tableChrome(t testing.TB) []halogentest.Parts {
	positioned := func(position schema.RecordActionsPosition) func(p *post) *table.Table {
		return func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Status)).RecordActionsPosition(position)
		}
	}
	place := func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
		return r.RecordActions(action.NewEditAction()).ToolbarActions(action.NewDeleteBulkAction())
	}

	return []halogentest.Parts{
		{Resource: new(placedOf(t, positioned(schema.RecordActionsPositionBeforeCells), place))},
		{Resource: new(placedOf(t, positioned(schema.RecordActionsPositionBeforeColumns), place))},
	}
}

func tableCards(t testing.TB) []halogentest.Parts {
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
	return []halogentest.Parts{
		{Resource: new(listOf(t, cards))},
		{Resource: new(listOf(t, cards))},
	}
}

func tableOptions(t testing.TB) []halogentest.Parts {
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
	return []halogentest.Parts{
		{Resource: new(placedOf(t, grouped, func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
			return r.RecordActions(action.NewRecordAction(Archive{})).ToolbarActions()
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).
				RecordClick(schema.RecordClickExpand).
				Expand(entries.New(entries.NewTextEntry(&p.Excerpt).Label("Excerpt"))).
				ExpandSingle()
		}))},
	}
}

func savedViews(t testing.TB) []halogentest.Parts {
	listed := halogentest.Parts{Resource: new(listOf(t, func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Status).Sortable())
	}))}

	return []halogentest.Parts{
		listed,
	}
}

func reordering(t testing.TB) []halogentest.Parts {
	build := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).WithoutPagination().DefaultSort(&p.Position, table.SortDirectionAsc).Reorderable(&p.Position)
	}
	return []halogentest.Parts{
		{Resource: new(listOf(t, build))},
		{Resource: new(listOf(t, build))},
	}
}

func tableQuery(t testing.TB) []halogentest.Parts {
	grouped := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title).Sortable(), table.NewTextColumn(&p.Status).Sortable()).Groups(table.NewGroup(&p.Status).Label("Status").Collapsible())
	}
	sorted := halogentest.Parts{Resource: new(listOf(t, grouped))}
	collapsed := halogentest.Parts{Resource: new(listOf(t, grouped))}
	tabs := halogentest.Parts{Resource: new(listOf(t, func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Tabs(table.NewTab("all").Label("All"),
			table.NewTab("drafts").Label("Drafts").Filter(&p.Status, "draft").BadgeCount().BadgeColor(schema.ColorWarning)).DefaultTab("drafts")
	}))}
	return []halogentest.Parts{
		sorted,
		collapsed,
		tabs,
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title).Searchable(), table.NewTextColumn(&p.Status).SearchableIndividually()).SearchDebounce(250 * time.Millisecond)
		}))},
	}
}

func summaries(t testing.TB) []halogentest.Parts {
	footer := halogentest.Parts{Resource: new(listOf(t, func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title),
			table.NewTextColumn(&p.Fee).Money("USD").Summarize(table.NewSum().Label("Total fees"), table.NewAverage()),
			table.NewTextColumn(&p.ReadingTime).Numeric(0).Suffix(" min").Summarize(table.NewRange()))
	}))}
	grouped := halogentest.Parts{Resource: new(listOf(t, func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Fee).Money("USD").Summarize(table.NewSum())).Groups(table.NewGroup(&p.Status).Label("Status"))
	}))}
	return []halogentest.Parts{
		footer,
		grouped,
	}
}

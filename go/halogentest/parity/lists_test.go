package parity

import (
	"maps"
	"testing"
	"time"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, conformance.Declarations{
		"v1/filter-layouts.json": filterLayouts,
		"v1/filter-forms.json":   filterForms,
		"v1/date-ranges.json":    dateRanges,
		"v1/table-layout.json":   tableLayout,
		"v1/table-chrome.json":   tableChrome,
		"v1/table-cards.json":    tableCards,
		"v1/table-options.json":  tableOptions,
		"v1/saved-views.json":    savedViews,
		"v1/reordering.json":     reordering,
		"v1/tree.json":           tree,
		"v1/board.json":          board,
		"v1/calendar.json":       calendar,
		"v1/planner.json":        planner,
		"v1/table-query.json":    tableQuery,
		"v1/summaries.json":      summaries,
		"v1/icon-counts.json":    iconCounts,
	})
}

var statuses = []form.SelectOption{form.Option("draft", "Draft"), form.Option("published", "Published")}

func filterLayouts(t testing.TB) []conformance.Parts {
	filtered := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Filters(
			table.NewSelectFilter(&p.Status).Options(statuses...).Multiple(),
			table.NewDateFilter(&p.PublishedAt).Time(),
		)
	}

	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return filtered(p).FiltersLayout(schema.FiltersLayoutAboveContent).FiltersFormColumns(3)
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return filtered(p).FiltersLayout(schema.FiltersLayoutDropdown).FiltersFormColumns(2)
		}))},
	}
}

type readingTime struct {
	Min *int64 `json:"min"`
	Max *int64 `json:"max"`
}

func dateRanges(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).
				Filters(
					table.NewDateFilter(&p.PublishedAt).Default(schema.DateRangeLast7Days),
					table.NewQueryBuilder().Label("Segment").Constraints(table.NewDateConstraint(&p.PublishedAt)),
				).
				FiltersLayout(schema.FiltersLayoutAboveContent)
		}))},
	}
}

func filterForms(t testing.TB) []conformance.Parts {
	status := func(p *post) *table.SelectFilter {
		return table.NewSelectFilter(&p.Status).Options(statuses...).AlwaysVisible()
	}

	return []conformance.Parts{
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
					table.NewFormQueryFilter("reading_time", func(i *readingTime) *form.Form {
						return form.New(
							form.NewTextInput(&i.Min).Label("From").Integer(),
							form.NewTextInput(&i.Max).Label("To").Integer(),
						).Columns(2)
					}).Label("Reading time"),
				).
				FiltersLayout(schema.FiltersLayoutBelowContent).
				FiltersFormSchema(table.NewFiltersGrid(1).Filters("reading_time"))
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).
				Filters(status(p), table.NewTernaryFilter(&p.Featured).Promoted()).
				FiltersLayout(schema.FiltersLayoutModal).
				FiltersFormWidth(schema.WidthXL).
				FiltersFormMaxHeight("24rem")
		}))},
	}
}

func tableLayout(t testing.TB) []conformance.Parts {
	toggled := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Status).Toggleable())
	}

	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return toggled(p).Selectable().Density(schema.TableDensityComfortable).WithoutQueryPersistence()
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return toggled(p)
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }))},
	}
}

func placedOf(t testing.TB, build func(p *post) *table.Table, place func(r *Resource[post]) *Resource[post]) schema.Resource {
	t.Helper()
	built := schemaOf(t, place(panels.NewResource[post]().Policy(allowAll[post]()).Table(build)))
	shown := listOf(t, build)
	shown.Table.RecordActions, shown.Table.ToolbarActions = built.Table.RecordActions, built.Table.ToolbarActions

	return shown
}

func tableChrome(t testing.TB) []conformance.Parts {
	positioned := func(position schema.RecordActionsPosition) func(p *post) *table.Table {
		return func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Status)).RecordActionsPosition(position)
		}
	}
	place := func(r *Resource[post]) *Resource[post] {
		return r.RecordActions(action.NewEditAction()).ToolbarActions(action.NewDeleteBulkAction())
	}

	return []conformance.Parts{
		{Resource: new(placedOf(t, positioned(schema.RecordActionsPositionBeforeCells), place))},
		{Resource: new(placedOf(t, positioned(schema.RecordActionsPositionBeforeColumns), place))},
	}
}

func tableCards(t testing.TB) []conformance.Parts {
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
	return []conformance.Parts{
		{Resource: new(listOf(t, cards))},
		{Resource: new(listOf(t, cards))},
	}
}

func tableOptions(t testing.TB) []conformance.Parts {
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
	return []conformance.Parts{
		{Resource: new(placedOf(t, grouped, func(r *Resource[post]) *Resource[post] {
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

func savedViews(t testing.TB) []conformance.Parts {
	listed := conformance.Parts{Resource: new(listOf(t, func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Status).Sortable())
	}))}

	return []conformance.Parts{
		listed,
	}
}

func reordering(t testing.TB) []conformance.Parts {
	build := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Reorderable(&p.Position)
	}
	return []conformance.Parts{
		{Resource: new(listOf(t, build))},
		{Resource: new(listOf(t, build))},
	}
}

func tree(t testing.TB) []conformance.Parts {
	build := func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).DefaultSort(&p.Position, table.SortDirectionAsc).Tree(&p.Parent)
	}
	return []conformance.Parts{
		{Resource: new(listOf(t, build))},
		{Resource: new(listOf(t, build))},
		{Resource: new(listOf(t, func(p *post) *table.Table { return build(p).Reorderable(&p.Position).MaxDepth(2) }))},
	}
}

func board(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).Board(table.NewBoard(&p.Stage).
				Columns(stageDraft, stageReady).
				Colors(table.ValueColor(stageDraft, schema.ColorGray), table.ValueColor(stageReady, schema.ColorSuccess)).
				Icons(table.ValueIcon(stageDraft, schema.IconPencilLine), table.ValueIcon(stageReady, schema.IconCircleCheck)))
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).Board(table.NewBoard(&p.AuthorID).Relationship(&p.Author, &p.Author.Name))
		}))},
	}
}

func calendar(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).Calendar(table.NewCalendar(&p.PublishedAt).Title(&p.Title))
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).
				Calendar(table.NewCalendar(&p.EmbargoOn).DefaultView(schema.CalendarViewAgenda).WithoutMoves())
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).
				Calendar(table.NewCalendar(&p.PublishedAt).Title(&p.Title).Color(schema.ColorSuccess))
		}))},
	}
}

func planner(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).
				Planner(table.NewPlanner(&p.PublishedAt).Relationship(&p.Author, &p.Author.Name).Title(&p.Title).Hours("08:00", "18:00"))
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).
				Planner(table.NewPlanner(&p.EmbargoOn).Relationship(&p.Author, &p.Author.Name).Color(schema.ColorSuccess).DefaultView(schema.PlannerViewMonth).WithoutMoves())
		}))},
	}
}

func tableQuery(t testing.TB) []conformance.Parts {
	grouped := func(by func(*table.Group) *table.Group) conformance.Parts {
		return conformance.Parts{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title).Sortable(), table.NewTextColumn(&p.Status).Sortable()).Groups(by(table.NewGroup(&p.Status).Label("Status")))
		}))}
	}
	tabs := conformance.Parts{Resource: new(listOf(t, func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title)).Tabs(table.NewTab("all").Label("All"),
			table.NewTab("drafts").Label("Drafts").Filter(&p.Status, "draft").BadgeCount().BadgeColor(schema.ColorWarning)).DefaultTab("drafts")
	}))}
	return []conformance.Parts{
		grouped((*table.Group).Collapsible),
		grouped((*table.Group).Collapsible),
		grouped((*table.Group).Collapsed),
		tabs,
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title).Searchable(), table.NewTextColumn(&p.Status).SearchableIndividually()).SearchDebounce(250 * time.Millisecond)
		}))},
	}
}

func summaries(t testing.TB) []conformance.Parts {
	footer := conformance.Parts{Resource: new(listOf(t, func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title),
			table.NewTextColumn(&p.Fee).Money("USD").Summarize(table.NewSum().Label("Total fees"), table.NewAverage()),
			table.NewTextColumn(&p.ReadingTime).Numeric(0).Suffix(" min").Summarize(table.NewRange()))
	}))}
	grouped := conformance.Parts{Resource: new(listOf(t, func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title), table.NewTextColumn(&p.Fee).Money("USD").Summarize(table.NewSum())).Groups(table.NewGroup(&p.Status).Label("Status"))
	}))}
	custom := conformance.Parts{Resource: new(listOf(t, func(p *post) *table.Table {
		return table.New(
			table.NewTextColumn(&p.Title).Summarize(table.NewCustomSummary[string]("first_title", db.Raw("min(title)")).Label("First title")),
			table.NewTextColumn(&p.Fee).Money("USD").Summarize(table.NewCustomSummary[float64]("unpaid", db.Raw("sum(fee)")).Label("Unpaid")))
	}))}
	return []conformance.Parts{
		footer,
		grouped,
		custom,
	}
}

func iconCounts(t testing.TB) []conformance.Parts {
	footer := conformance.Parts{Resource: new(listOf(t, func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title),
			table.NewIconColumn(&p.Published).Boolean().
				Labels(table.ValueLabel(true, "Live"), table.ValueLabel(false, "Not live")).
				Summarize(table.NewCount().Icons()))
	}))}
	grouped := conformance.Parts{Resource: new(listOf(t, func(p *post) *table.Table {
		return table.New(table.NewTextColumn(&p.Title),
			table.NewIconColumn(&p.Status).
				Icons(table.ValueIcon("draft", "pencil"), table.ValueIcon("published", "check")).
				Labels(table.ValueLabel("draft", "Draft"), table.ValueLabel("published", "Published")).
				IconOnly().
				Summarize(table.NewCount().Icons().Label("Posts"))).
			Groups(table.NewGroup(&p.Status).Label("Status"))
	}))}
	return []conformance.Parts{footer, grouped}
}

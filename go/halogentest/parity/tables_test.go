package parity

import (
	"context"
	"maps"
	"testing"
	"time"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, conformance.Declarations{
		"v1/text-column.json":        textColumn,
		"v1/icon-column.json":        iconColumn,
		"v1/icon-column-labels.json": iconColumnLabels,
		"v1/text-column-icons.json":  textColumnIcons,
		"v1/progress-column.json":    progressColumn,
		"v1/sparkline-column.json":   sparklineColumn,
		"v1/cell-links.json":         cellLinks,
		"v1/record-currency.json":    recordCurrency,
		"v1/minor-units.json":        minorUnits,
		"v1/record-peek.json":        recordPeek,
		"v1/column-details.json":     columnDetails,
		"v1/filters.json":            filters,
		"v1/table-pagination.json":   tablePagination,
		"v1/tables.json":             tables,
	})
}

func listOf(t testing.TB, build func(p *post) *table.Table) schema.Resource {
	t.Helper()
	probe, p := bind.NewProbe[post]()
	bound, err := build(p).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	shown, err := bind.AdjustTable(t.Context(), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}

	return schema.Resource{
		Slug:                 "posts",
		ModelLabel:           "post",
		PluralModelLabel:     "posts",
		NavigationLabel:      "Posts",
		RecordRouteKeyName:   "id",
		RecordTitleAttribute: new("title"),
		Form:                 schema.Form{Components: []schema.Component{}},
		Table:                shown,
	}
}

func textColumn(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title).Sortable().Searchable().Description(&p.Excerpt).Wrap().LineClamp(2),
				table.NewTextColumn(&p.Status).
					Badge().
					Colors(table.ValueColor("draft", schema.ColorGray), table.ValueColor("published", schema.ColorSuccess)).
					Labels(table.ValueLabel("published", "Live")),
				table.NewTextColumn(&p.PublishedAt).DateTime().Sortable().Placeholder("Not yet"),
				table.NewTextColumn(&p.CreatedAt).Since(),
				table.NewTextColumn(&p.EmbargoOn).Date(),
				table.NewTextColumn(&p.Fee).Money("USD").Alignment(schema.AlignmentEnd),
				table.NewTextColumn(&p.ReadingTime).Numeric(0).Suffix(" min"),
			)
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Tags).List().LimitList(1),
				table.NewTextColumn(&p.Slug).Icon("link").Copyable().Tooltip("The post's URL").Color(schema.ColorPrimary).Limit(20),
				table.NewTextColumn(&p.Status).Default("draft").Prefix("Status: "),
				table.NewComputedTextColumn("words", func(context.Context, *post) any { return 1200 }).Label("Words").Numeric(0),
			)
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Author.Name).Label("Author").Avatar().Sortable().Searchable(),
				table.NewCountTextColumn(&p.Author).Label("Authors"),
				table.NewSumTextColumn(&p.Author, func(s *staff) *int64 { return &s.ID }).Label("Author ids"),
				table.NewMaxTextColumn(&p.Comments, func(c *comment) *time.Time { return &c.CreatedAt }).Label("Last comment").Date(),
			)
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title).Toggleable().Width("40%"),
				table.NewTextColumn(&p.Slug).ToggleableHiddenByDefault(),
				table.NewTextColumn(&p.Status).VisibleFrom(schema.ContainerSize3XL).HeaderTooltip("Where the post is in its review"),
			)
		}))},
	}
}

func columnDetails(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.ID).Label("ID"),
				table.NewTextColumn(&p.Title),
				table.NewTextColumn(&p.Featured),
				table.NewExistsIconColumn(&p.Author).Label("Credited"),
			)
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewTextColumn(&p.Status).HeaderTooltip("Where the post is in its review"),
			)
		}))},
	}
}

func filters(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).
				Filters(
					table.NewTernaryFilter(&p.Published).Placeholder("Any").TrueLabel("Published").FalseLabel("Drafts"),
					table.NewSelectFilter(&p.Status).
						Options(form.Option("draft", "Draft"), form.Option("published", "Published")).
						Multiple().
						Default("draft"),
					table.NewDateFilter(&p.PublishedAt),
					table.NewQueryFilter("long_reads").Label("Long reads").Toggle(),
				).
				FiltersLayout(schema.FiltersLayoutAboveContent)
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).
				Filters(
					table.NewRelationshipSelectFilter(&p.Author, &p.Author.Name).
						Label("Author").
						Searchable().
						Preload().
						EmptyOption().
						EmptyOptionLabel("Nobody"),
					table.NewTernaryFilter(&p.Featured).Default(true),
				).
				FiltersLayout(schema.FiltersLayoutDropdown)
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			rust := func(context.Context, string) ([]schema.SelectOption, error) {
				return []schema.SelectOption{{Value: "rust", Label: "Rust"}}, nil
			}
			return table.New(table.NewTextColumn(&p.Title)).
				Filters(
					table.NewQuerySelectFilter("topics").
						Placeholder("Any topic").
						Multiple().
						SearchResultsFunc(rust).
						OptionLabelsFunc(func(ctx context.Context, _ []string) ([]schema.SelectOption, error) { return rust(ctx, "") }),
				).
				FiltersLayout(schema.FiltersLayoutDropdown)
		}))},
	}
}

func iconColumn(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewIconColumn(&p.Published).Boolean().Sortable(),
				table.NewIconColumn(&p.Featured).TrueIcon("star").FalseColor(schema.ColorGray),
				table.NewIconColumn(&p.Status).
					Icons(table.ValueIcon("draft", "pencil"), table.ValueIcon("published", "check")).
					Colors(table.ValueColor("published", schema.ColorSuccess)),
			)
		}))},
	}
}

func progressColumn(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewProgressColumn(&p.Position).Label("Checklist").Max(&p.ReadingTime).Sortable(),
				table.NewProgressColumn(&p.ReadingTime).MaxValue(20).Color(schema.ColorInfo).Placeholder("Not measured"),
				table.NewProgressColumn(&p.Fee).MaxValue(2000).LowerIsBetter(),
			)
		}))},
	}
}

func sparklineColumn(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewSparklineColumn(&p.Comments, func(c *comment) *time.Time { return &c.CreatedAt }).Per(schema.IntervalWeek).Last(4).
					Label("Comments per week").Color(schema.ColorInfo).Placeholder("No comments"),
				table.NewLoadedSparklineColumn("views", func(p *post) int64 { return p.ID }, dailyViews),
			)
		}))},
	}
}

func dailyViews(context.Context, []int64) (map[int64][]float64, error) { return nil, nil }

// The labels, the colors and the icons that the enum setters read.
type postStatus string

func (s postStatus) Label() string {
	if s == "draft" {
		return "Draft"
	}

	return "Published"
}

func (s postStatus) Color() schema.Color {
	if s == "draft" {
		return schema.ColorGray
	}

	return schema.ColorSuccess
}

func (s postStatus) Icon() schema.Icon {
	if s == "draft" {
		return "pencil"
	}

	return "check"
}

func textColumnIcons(t testing.TB) []conformance.Parts {
	statuses := []postStatus{"draft", "published"}

	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewTextColumn(&p.Status).Badge().EnumLabels(statuses...).EnumColors(statuses...).EnumIcons(statuses...),
				table.NewTextColumn(&p.Tags).Badge().Icons(table.ValueIcon("rust", "code")),
				table.NewTextColumn(&p.ReadingTime).Icon("clock").Icons(table.ValueIcon(7, "zap")),
			)
		}))},
	}
}

func iconColumnLabels(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewIconColumn(&p.Published).Boolean().Labels(table.ValueLabel(true, "Live"), table.ValueLabel(false, "Not live")),
				table.NewIconColumn(&p.Status).
					Icons(table.ValueIcon("draft", "pencil"), table.ValueIcon("published", "check")).
					Labels(table.ValueLabel("draft", "Draft"), table.ValueLabel("published", "Published")).
					IconOnly(),
			)
		}))},
	}
}

func cellLinks(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewTextColumn(&p.Status).URLFunc(func(_ context.Context, _ *post) (string, error) { return "", nil }).OpenURLInNewTab(),
			)
		}))},
		{Resource: new(tableOf(t, func(p *article) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewImageColumn(&p.Cover).Alt("The post's cover").URLFunc(func(_ context.Context, _ *article) (string, error) { return "", nil }).OpenURLInNewTab(),
			)
		}))},
	}
}

func recordCurrency(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewTextColumn(&p.Fee).MoneyFunc(func(*post) string { return "JPY" }),
				table.NewTextColumn(&p.ReadingTime).Label("Deposit").Money("EUR").MoneyFunc(func(*post) string { return "" }),
			)
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&s.Fee).MoneyFunc(func(*article) string { return "JPY" }),
				entries.NewTextEntry(&s.ReadingTime).Label("Deposit").Money("EUR").MoneyFunc(func(*article) string { return "" }),
			)
		}))},
	}
}

func minorUnits(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewTextColumn(&p.Fee).MoneyFunc(func(*post) string { return "JPY" }).MinorUnits(),
				table.NewTextColumn(&p.ReadingTime).Label("Deposit").Money("EUR").MoneyFunc(func(*post) string { return "" }).MinorUnits(),
			)
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&s.Fee).MoneyFunc(func(*article) string { return "JPY" }).MinorUnits(),
				entries.NewTextEntry(&s.ReadingTime).Label("Deposit").Money("EUR").MinorUnits(),
			)
		}))},
	}
}

func recordPeek(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewTextColumn(&p.Author.Name).Label("Author").Peek(),
			)
		}))},
		{Infolist: new(infolistOf(t, func(s *article) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&s.Author.Name).Label("Author").Peek())
		}))},
	}
}

func tablePagination(t testing.TB) []conformance.Parts {
	titled := func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }

	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table { return titled(p).ExtremePaginationLinks() }))},
		{Resource: new(listOf(t, func(p *post) *table.Table { return titled(p).Paginated(10, 25).AllPaginationPageOption() }))},
		{Resource: new(actionsOf(t, func(r *Resource[post]) *Resource[post] {
			return r.RecordActions().ToolbarActions(action.NewBulkAction(PublishSelected{}))
		}))},
	}
}

func tables(t testing.TB) []conformance.Parts {
	titled := func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }
	transfers := conformance.Parts{Resource: new(listOf(t, titled))}
	resource := panels.NewResource[post]().
		Policy(allowAll[post]()).
		Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title), form.NewTextInput(&p.Excerpt)) }).
		Table(titled).
		Import(func(p *post) *imports.Importer {
			return imports.New(imports.NewColumn(&p.Title).RequiredMapping(), imports.NewColumn(&p.Excerpt).Label("Summary")).CSVEncoding("windows-1258").MaxRows(1000)
		}).
		Export(func(*post) *export.Exporter { return export.New() }).
		ToolbarActions(action.NewImportAction(), action.NewExportAction())
	built := schemaOf(t, resource)
	// No builder sets the reserved live yet, and the case's list has no
	// export's columns, as Rust's declaration sets the importer alone.
	transfers.Resource.Table.ToolbarActions, transfers.Resource.Table.Importer, transfers.Resource.Table.Live = built.Table.ToolbarActions, built.Table.Importer, &schema.Live{}

	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title).Sortable(), table.NewTextColumn(&p.Status)).
				Searchable(&p.Title).
				Tabs(
					table.NewTab("all").Label("All"),
					table.NewTab("drafts").Label("Drafts").Icon("pencil").Filter(&p.Status, "draft").BadgeCount(),
				).
				DefaultSort(&p.Title, table.SortDirectionDesc).
				Poll(30 * time.Second)
		}))},
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return titled(p).EmptyStateHeading("No posts yet").EmptyStateDescription("Write the first one.").EmptyStateIcon("file-text")
		}))},
		transfers,
	}
}

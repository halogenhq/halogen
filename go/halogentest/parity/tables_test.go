package parity

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"testing"
	"time"

	"go.laravel.com/pagination"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"tables/text-column":        textColumn,
		"tables/icon-column":        iconColumn,
		"tables/icon-column-labels": iconColumnLabels,
		"tables/cell-links":         cellLinks,
		"tables/column-details":     columnDetails,
		"tables/filters":            filters,
		"tables/table-pagination":   tablePagination,
		"tables/tables":             tables,
	})
}

// posts are the records of the tables' cases: a published post and a draft.
var posts = jsontext.Value(`[
	{"id": 1, "title": "Rust in production", "status": "published", "published": true, "featured": true,
	 "published_at": "2026-11-02T09:30:00Z", "created_at": "2026-10-30T12:00:00Z", "embargo_on": "2026-11-01",
	 "reading_time": 7, "fee": 1250.5, "tags": ["rust", "ops"], "excerpt": "What a year of Rust services taught us.",
	 "cover": "/storage/covers/rust.jpg", "author_id": 3},
	{"id": 2, "title": "Draft: async traits", "status": "draft", "published": false, "featured": false,
	 "published_at": null, "created_at": "2026-11-20T08:00:00Z", "embargo_on": null, "reading_time": null,
	 "fee": null, "tags": [], "excerpt": null, "cover": null, "author_id": 4}
]`)

// listCase is a case of a table's corpus file: the posts' resource with the
// table that build declares, its records, and what the list shows.
func listCase(t testing.TB, name string, build func(p *post) *table.Table, records jsontext.Value, expect ...any) map[string]any {
	t.Helper()
	probe, p := bind.NewProbe[post]()
	bound, err := build(p).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}

	return map[string]any{
		"name": name,
		"resource": schema.Resource{
			Slug:                 "posts",
			ModelLabel:           "post",
			PluralModelLabel:     "posts",
			NavigationLabel:      "Posts",
			RecordRouteKeyName:   "id",
			RecordTitleAttribute: new("title"),
			Form:                 schema.Form{Components: []schema.Component{}},
			Table:                bound.Schema,
		},
		"records": records,
		"expect":  expect,
	}
}

func textColumn(t testing.TB) []any {
	return []any{
		listCase(t, "sortable and searchable text, a badge, dates, money and a description",
			func(p *post) *table.Table {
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
			},
			posts,
			role("columnheader", "Title"), text("Rust in production"), text("Live"), text("Not yet"), text("$1,250.50"), text("7 min"),
		),
		listCase(t, "a list, an icon, a tooltip, a copy button, a default and a computed state",
			func(p *post) *table.Table {
				return table.New(
					table.NewTextColumn(&p.Tags).List().LimitList(1),
					table.NewTextColumn(&p.Slug).Icon("link").Copyable().Tooltip("The post's URL").Color(schema.ColorPrimary).Limit(20),
					table.NewTextColumn(&p.Status).Default("draft").Prefix("Status: "),
					table.NewComputedTextColumn("words", func(*post) any { return 1200 }).Label("Words").Numeric(0),
				)
			},
			posts,
			role("columnheader", "Tags"), role("columnheader", "Words"), text("rust"),
		),
		listCase(t, "a related record's attribute, a count and a sum",
			func(p *post) *table.Table {
				return table.New(
					table.NewRelationshipTextColumn(&p.Author, "name").Label("Author").Sortable().Searchable(),
					table.NewCountTextColumn(&p.Author).Label("Authors"),
					table.NewSumTextColumn(&p.Author, "id").Label("Author ids"),
				)
			},
			jsontext.Value(`[{"id": 1, "title": "Rust in production", "author__name": "Ada Lovelace", "author_count": 1, "author_sum_id": 3}]`),
			role("columnheader", "Author"), text("Ada Lovelace"),
		),
		clicking(listCase(t, "columns that the user toggles, a width, a breakpoint and a header tooltip",
			func(p *post) *table.Table {
				return table.New(
					table.NewTextColumn(&p.Title).Toggleable().Width("40%"),
					table.NewTextColumn(&p.Slug).ToggleableHiddenByDefault(),
					table.NewTextColumn(&p.Status).VisibleFrom(schema.ContainerSize3XL).HeaderTooltip("Where the post is in its review"),
				)
			},
			posts,
			role("columnheader", "Title"), roleNamed("button", "table.columns"), text("Rust in production"),
		), roleNamed("button", "table.view")),
	}
}

func columnDetails(t testing.TB) []any {
	return []any{
		listCase(t, "an exists icon, a boolean as yes or no, and each row's link named by the record's title",
			func(p *post) *table.Table {
				return table.New(
					table.NewTextColumn(&p.ID).Label("ID"),
					table.NewTextColumn(&p.Title),
					table.NewTextColumn(&p.Featured),
					table.NewExistsIconColumn(&p.Author).Label("Credited"),
				)
			},
			jsontext.Value(`[
				{"id": 1, "title": "Rust in production", "featured": true, "author_exists": true},
				{"id": 2, "title": "Draft: async traits", "featured": false, "author_exists": false}
			]`),
			role("link", "Rust in production"), role("link", "Draft: async traits"), text("No"),
			roleNamed("img", "values.true"), roleNamed("img", "values.false"),
		),
		clicking(listCase(t, "a header tooltip that a press opens",
			func(p *post) *table.Table {
				return table.New(
					table.NewTextColumn(&p.Title),
					table.NewTextColumn(&p.Status).HeaderTooltip("Where the post is in its review"),
				)
			},
			posts,
			role("tooltip", "Where the post is in its review"),
		), role("button", "Where the post is in its review")),
	}
}

func filters(t testing.TB) []any {
	return []any{
		listCase(t, "ternary, select, date and query filters above the table",
			func(p *post) *table.Table {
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
			},
			posts,
			role("combobox", "Published"), role("combobox", "Status"), role("group", "Published at"), role("switch", "Long reads"),
		),
		listCase(t, "a relationship filter with an empty option, in a dropdown",
			func(p *post) *table.Table {
				return table.New(table.NewTextColumn(&p.Title)).
					Filters(
						table.NewRelationshipSelectFilter(&p.Author, "name").
							Label("Author").
							Searchable().
							Preload().
							EmptyOption().
							EmptyOptionLabel("Nobody"),
						table.NewTernaryFilter(&p.Featured).Default(true),
					).
					FiltersLayout(schema.FiltersLayoutDropdown)
			},
			posts,
			roleNamed("button", "table.filters.label"),
		),
	}
}

func iconColumn(t testing.TB) []any {
	return []any{listCase(t, "a yes or no icon, and icons and colors by value",
		func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewIconColumn(&p.Published).Boolean().Sortable(),
				table.NewIconColumn(&p.Featured).TrueIcon("star").FalseColor(schema.ColorGray),
				table.NewIconColumn(&p.Status).
					Icons(table.ValueIcon("draft", "pencil"), table.ValueIcon("published", "check")).
					Colors(table.ValueColor("published", schema.ColorSuccess)),
			)
		},
		posts,
		role("columnheader", "Published"), role("columnheader", "Featured"), role("columnheader", "Status"),
	)}
}

func iconColumnLabels(t testing.TB) []any {
	return []any{listCase(t, "labels beside a yes or no icon, and labels on hover and focus of icons by value",
		func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewIconColumn(&p.Published).Boolean().Labels(table.ValueLabel(true, "Live"), table.ValueLabel(false, "Not live")),
				table.NewIconColumn(&p.Status).
					Icons(table.ValueIcon("draft", "pencil"), table.ValueIcon("published", "check")).
					Labels(table.ValueLabel("draft", "Draft"), table.ValueLabel("published", "Published")).
					IconOnly(),
			)
		},
		posts,
		role("columnheader", "Published"), role("columnheader", "Status"), text("Not live"), role("img", "Draft"),
	)}
}

func cellLinks(t testing.TB) []any {
	var records []map[string]any
	if err := json.Unmarshal(posts, &records); err != nil {
		t.Fatal(err)
	}
	// The list runs URLFunc on the server, which gives the published post
	// its status page.
	records[0][schema.CellStates] = map[string]any{"status": map[string]any{"url": "https://example.com/status/published"}}
	linked, err := json.Marshal(records)
	if err != nil {
		t.Fatal(err)
	}

	return []any{listCase(t, "a status that links to its page on another site, in a new tab, where its row carries a URL",
		func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title),
				table.NewTextColumn(&p.Status).URLFunc(func(*post) string { return "" }).OpenURLInNewTab(),
			)
		},
		linked,
		role("link", "published"), text("draft"),
	)}
}

// onPage puts listed on page of a list of total posts, ten to a page, as
// the paginator of the page's props, without its records.
func onPage(t testing.TB, listed map[string]any, page, total int) map[string]any {
	t.Helper()
	var records []jsontext.Value
	if err := json.Unmarshal(posts, &records); err != nil {
		t.Fatal(err)
	}
	encoded, err := json.Marshal(pagination.New(records, total, pagination.Page{Number: page, Size: 10}))
	if err != nil {
		t.Fatal(err)
	}
	var paginator map[string]any
	if err := json.Unmarshal(encoded, &paginator); err != nil {
		t.Fatal(err)
	}
	delete(paginator, "data")

	return withProps(listed, map[string]any{"paginator": paginator})
}

func tablePagination(t testing.TB) []any {
	titled := func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }

	return []any{
		onPage(t, listCase(t, "links to the first and last pages, and a field that goes to a typed page",
			func(p *post) *table.Table { return titled(p).ExtremePaginationLinks() }, posts,
			roleNamed("button", "table.pagination.first"),
			roleNamed("button", "table.pagination.last"),
			roleNamed("spinbutton", "table.pagination.jump"),
		), 15, 300),
		clicking(listCase(t, "a page size of every record a selection holds",
			func(p *post) *table.Table { return titled(p).Paginated(10, 25).AllPaginationPageOption() }, posts,
			roleNamed("option", "table.pagination.all"),
		), roleNamed("combobox", "table.pagination.per_page")),
		onPage(t, clicking(actionsCase(t, "every matching record selected but one",
			func(r *halogen.Resource[post, staff]) *halogen.Resource[post, staff] {
				return r.RecordActions().ToolbarActions(action.NewBulkAction(PublishSelected{}))
			}, posts,
			map[string]any{"text": map[string]any{"message": "table.selection.all_matching_except", "replace": map[string]any{"count": "119", "records": "120 posts"}}},
		),
			roleNamed("checkbox", "table.selection.select_page"),
			map[string]any{"role": "button", "name": map[string]any{"message": "table.selection.select_all", "replace": map[string]any{"records": "120 posts"}}},
			roleNamed("checkbox", "table.selection.select_row"),
		), 1, 120),
	}
}

func tables(t testing.TB) []any {
	titled := func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) }
	transfers := listCase(t, "a list that refreshes as records change, exports and imports", titled, posts,
		roleNamed("button", "table.export"), roleNamed("button", "table.import"))
	resource := halogen.NewResource[post, staff]().
		Policy(allowAll[post]()).
		Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title), form.NewTextInput(&p.Excerpt)) }).
		Table(titled).
		Import(func(p *post) *imports.Importer {
			return imports.New(imports.NewColumn(&p.Title).RequiredMapping(), imports.NewColumn(&p.Excerpt).Label("Summary")).MaxRows(1000)
		}).
		Export(func(*post) *export.Exporter { return export.New() }).
		ToolbarActions(action.NewImportAction(), action.NewExportAction())
	if err := resource.Boot(); err != nil {
		t.Fatal(err)
	}
	built := declared(t, resource)
	shown := transfers["resource"].(schema.Resource)
	// No builder sets the reserved live yet, and the case's list has no
	// export's columns, as Rust's declaration sets the importer alone.
	shown.Table.ToolbarActions, shown.Table.Importer, shown.Table.Live = built.Table.ToolbarActions, built.Table.Importer, &schema.Live{}
	transfers["resource"] = shown

	return []any{
		listCase(t, "tabs with badges, a default sort, page sizes and a poll",
			func(p *post) *table.Table {
				return table.New(table.NewTextColumn(&p.Title).Sortable(), table.NewTextColumn(&p.Status)).
					Searchable(&p.Title).
					Tabs(
						table.NewTab("all").Label("All"),
						table.NewTab("drafts").Label("Drafts").Icon("pencil").Filter(&p.Status, "draft").BadgeCount(),
					).
					DefaultSort(&p.Title, table.SortDirectionDesc).
					Poll(30 * time.Second)
			},
			posts,
			role("tab", "All"), role("tab", "Drafts"), roleNamed("textbox", "table.search"), role("columnheader", "Title"),
		),
		listCase(t, "an empty list with its own heading, description and icon",
			func(p *post) *table.Table {
				return titled(p).EmptyStateHeading("No posts yet").EmptyStateDescription("Write the first one.").EmptyStateIcon("file-text")
			},
			jsontext.Value(`[]`),
			text("No posts yet"), text("Write the first one."),
		),
		transfers,
	}
}

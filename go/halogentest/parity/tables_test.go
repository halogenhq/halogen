package parity

import (
	"encoding/json/jsontext"
	"maps"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"tables/icon-column": iconColumn,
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
	bound, err := build(p).BindTable(probe, "title")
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

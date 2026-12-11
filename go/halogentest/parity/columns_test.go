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
		"tables/image-column": imageColumn,
	})
}

// featureCase is a case of a table's corpus file over the posts' features,
// as listCase is over the posts.
func featureCase(t testing.TB, name string, build func(f *feature) *table.Table, records jsontext.Value, expect ...any) map[string]any {
	t.Helper()
	probe, f := bind.NewProbe[feature]()
	bound, err := build(f).BindTable(probe, "")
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

func imageColumn(t testing.TB) []any {
	return []any{featureCase(t, "an image with its text alternative, and stacked decorative images",
		func(f *feature) *table.Table {
			return table.New(
				table.NewTextColumn(&f.Title),
				table.NewImageColumn(&f.Cover).Alt("Cover").Circular().ImageHeight(40),
				table.NewImageColumn(&f.Gallery).Decorative().Stacked().Limit(2),
			)
		},
		jsontext.Value(`[{"id": 1, "title": "Rust in production", "cover": "/storage/covers/rust.jpg",
			"gallery": ["/storage/a.jpg", "/storage/b.jpg", "/storage/c.jpg"]}]`),
		role("columnheader", "Cover"), role("img", "Cover"), role("columnheader", "Gallery"),
	)}
}

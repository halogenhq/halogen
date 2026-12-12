package parity

import (
	"maps"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{"tables/custom-colors": customColors})
}

func customColors(t testing.TB) []any {
	teal := schema.CustomColor("teal")

	return []any{
		listCase(t, "text, a badge and an icon in a color that the panel registers",
			func(p *post) *table.Table {
				return table.New(
					table.NewTextColumn(&p.Title).Color(teal),
					table.NewTextColumn(&p.Status).
						Badge().
						Colors(table.ValueColor("draft", schema.ColorGray), table.ValueColor("published", teal)),
					table.NewIconColumn(&p.Featured).TrueIcon("star").TrueColor(teal),
				)
			},
			posts,
			map[string]any{"role": "columnheader", "name": "Status"},
			map[string]any{"role": "columnheader", "name": "Featured"},
			map[string]any{"text": "Rust in production"},
		),
	}
}

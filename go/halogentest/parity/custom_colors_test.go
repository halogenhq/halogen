package parity

import (
	"maps"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{"v1/custom-colors.json": customColors})
}

func customColors(t testing.TB) []halogentest.Parts {
	teal := schema.CustomColor("teal")

	return []halogentest.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Title).Color(teal),
				table.NewTextColumn(&p.Status).
					Badge().
					Colors(table.ValueColor("draft", schema.ColorGray), table.ValueColor("published", teal)),
				table.NewIconColumn(&p.Featured).TrueIcon("star").TrueColor(teal),
			)
		}))},
	}
}

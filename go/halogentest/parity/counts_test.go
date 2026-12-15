package parity

import (
	"maps"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"v1/table-counts.json": tableCounts,
	})
}

func tableCounts(t testing.TB) []halogentest.Parts {
	refine := halogentest.Parts{Resource: new(listOf(t, func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title).Searchable()) }))}

	return []halogentest.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)).CountLimit(100) }))},
		refine,
	}
}

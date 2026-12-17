package parity

import (
	"maps"
	"testing"

	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, conformance.Declarations{
		"v1/table-counts.json": tableCounts,
	})
}

func tableCounts(t testing.TB) []conformance.Parts {
	refine := conformance.Parts{Resource: new(listOf(t, func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title).Searchable()) }))}

	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)).CountLimit(100) }))},
		refine,
	}
}

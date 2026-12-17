package parity

import (
	"context"
	"maps"
	"testing"

	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, conformance.Declarations{
		"v1/table-lazy-loaded.json": tableLazyLoaded,
		"v1/lazy-column-state.json": lazyColumnState,
	})
}

func tableLazyLoaded(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).LazyLoaded()
		}))},
	}
}

func lazyColumnState(t testing.TB) []conformance.Parts {
	columns := func(p *post) *table.Table {
		return table.New(
			table.NewTextColumn(&p.Title),
			table.NewComputedTextColumn("reach", func(context.Context, *post) any { return "Trending" }).Lazy(),
		)
	}
	return []conformance.Parts{
		{Resource: new(listOf(t, columns))},
	}
}

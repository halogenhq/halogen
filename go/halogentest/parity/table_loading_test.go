package parity

import (
	"maps"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"v1/table-lazy-loaded.json": tableLazyLoaded,
		"v1/lazy-column-state.json": lazyColumnState,
	})
}

func tableLazyLoaded(t testing.TB) []halogentest.Parts {
	return []halogentest.Parts{
		{Resource: new(listOf(t, func(p *post) *table.Table {
			return table.New(table.NewTextColumn(&p.Title)).LazyLoaded()
		}))},
	}
}

func lazyColumnState(t testing.TB) []halogentest.Parts {
	columns := func(p *post) *table.Table {
		return table.New(
			table.NewTextColumn(&p.Title),
			table.NewComputedTextColumn("reach", func(*post) any { return "Trending" }).Lazy(),
		)
	}
	return []halogentest.Parts{
		{Resource: new(listOf(t, columns))},
	}
}

package parity

import (
	"maps"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"tables/table-lazy-loaded": tableLazyLoaded,
		"tables/lazy-column-state": lazyColumnState,
	})
}

func tableLazyLoaded(t testing.TB) []any {
	return []any{
		listCase(t, "a list that loads its records after its page",
			func(p *post) *table.Table {
				return table.New(table.NewTextColumn(&p.Title)).LazyLoaded()
			},
			posts,
			map[string]any{"role": "columnheader", "name": "Title"},
		),
	}
}

func lazyColumnState(t testing.TB) []any {
	columns := func(p *post) *table.Table {
		return table.New(
			table.NewTextColumn(&p.Title),
			table.NewComputedTextColumn("reach", func(*post) any { return "Trending" }).Lazy(),
		)
	}
	listed := listCase(t, "a lazy column's value, which the page's lazy states hold apart from the row, and a placeholder for a row that waits for its own",
		columns,
		posts,
		map[string]any{"role": "columnheader", "name": "Reach"},
		map[string]any{"text": "Trending"},
	)
	// The page holds the lazy states of the first post alone: the second's
	// row waits for its own.
	probe, p := bind.NewProbe[post]()
	bound, err := columns(p).BindTable(probe, "")
	if err != nil {
		t.Fatal(err)
	}
	listed["props"] = map[string]any{"lazyStates": map[string]schema.ResourceRecord{"1": bound.LazyStates(&post{ID: 1})}}

	return []any{listed}
}

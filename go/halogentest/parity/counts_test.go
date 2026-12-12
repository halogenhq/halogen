package parity

import (
	"maps"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"tables/table-counts": tableCounts,
	})
}

func tableCounts(t testing.TB) []any {
	capped := func(count string) map[string]any {
		return map[string]any{"text": map[string]any{
			"message": "table.pagination.capped_range",
			"replace": map[string]any{"from": "1", "to": "2", "count": count},
		}}
	}
	refine := onPage(t, listCase(t, "a search that finds more records than the list reads, which asks to be refined",
		func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title).Searchable()) }, posts,
		capped("100"), map[string]any{"text": map[string]any{"message": "table.search_capped"}},
	), 1, 100)
	refine["props"].(map[string]any)["searchCapped"] = true

	return []any{
		onPage(t, listCase(t, "a total past the count limit, which reads as that many and more, on a page with no number of pages",
			func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)).CountLimit(100) }, posts,
			capped("100"),
			map[string]any{"text": map[string]any{"message": "table.pagination.current_page", "replace": map[string]any{"page": "1"}}},
		), 1, 101),
		refine,
	}
}

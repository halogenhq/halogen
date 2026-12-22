// Package admin holds the examples for docs/test-and-deploy/performance.md.
package admin

//#region test-and-deploy/performance/1
import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrderTable lists the latest orders first, counts 10,000 at most and finds
// any part of a number.
func OrderTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
		table.NewTextColumn(&o.PlacedAt).DateTime().Sortable(),
	).
		DefaultSort(&o.PlacedAt, table.SortDirectionDesc).
		CountLimit(10_000).
		SearchMode(schema.SearchModeTrigram)
}

//#endregion test-and-deploy/performance/1

// Package admin holds the query filter's samples of the page "Filters"
// (docs/tables/filters.md).
package admin

import (
	"go.laravel.com/model"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/query-filter-1

// LowStock keeps the products to reorder, below 10 units.
func LowStock() *table.QueryFilter {
	return table.NewQueryFilter("low_stock").
		Label("Low stock").
		Scope(func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
			return query.WhereLt("stock", 10)
		})
}

//#endregion tables/filters/query-filter-1

//#region tables/filters/query-filter-toggle

// LowStockToggle shows a switch in place of the checkbox.
func LowStockToggle() *table.QueryFilter {
	return table.NewQueryFilter("low_stock").
		Label("Low stock").
		Toggle().
		Scope(func(query *model.Builder[models.Product]) *model.Builder[models.Product] {
			return query.WhereLt("stock", 10)
		})
}

//#endregion tables/filters/query-filter-toggle

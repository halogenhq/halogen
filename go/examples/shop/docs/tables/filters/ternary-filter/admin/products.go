// Package admin holds the ternary filter's samples of the page "Filters"
// (docs/tables/filters.md).
package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/ternary-filter-3

// Featured offers the products on the home page, or the others.
func Featured(p *models.Product) *table.TernaryFilter {
	return table.NewTernaryFilter(&p.Featured)
}

//#endregion tables/filters/ternary-filter-3

//#region tables/filters/ternary-filter-default

// OpenOnFeatured opens the list on the products on the home page.
func OpenOnFeatured(p *models.Product) *table.TernaryFilter {
	return table.NewTernaryFilter(&p.Featured).Default(true)
}

//#endregion tables/filters/ternary-filter-default

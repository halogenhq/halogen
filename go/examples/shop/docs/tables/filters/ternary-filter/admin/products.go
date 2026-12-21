package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/ternary-filter-3

// Featured opens the list on the products that the store's home page shows.
func Featured(p *models.Product) *table.TernaryFilter {
	return table.NewTernaryFilter(&p.Featured).
		Label("On the home page").
		Default(true)
}

//#endregion tables/filters/ternary-filter-3

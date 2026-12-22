package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/grouping/2

// ProductsTable groups the products by category.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Price).Money("USD"),
	).Groups(table.NewRelationshipGroup(&p.Category, "name"))
}

//#endregion tables/grouping/2

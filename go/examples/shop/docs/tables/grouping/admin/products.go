package admin

//#region tables/grouping/2
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// ProductsTable offers a group for each category.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name).Sortable(),
		table.NewTextColumn(&p.Price).Money("USD"),
	).Groups(table.NewRelationshipGroup(&p.Category, "name").Collapsible())
}

//#endregion tables/grouping/2

package admin

//#region tables/relationship-columns/related
import (
	"halogenhq.dev/halogen/table"

	"shop/admin/plugins"
	"shop/models"
)

// ReorderPointsTable lists the products with the stock at which the shop
// orders more.
func ReorderPointsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewRelatedTextColumn[models.Product, *int]("reorder_below", plugins.ReorderPoints{}).
			Label("Reorder below").
			Placeholder("Default"),
	)
}

//#endregion tables/relationship-columns/related

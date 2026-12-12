package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/relationship-columns/5

// EverSoldTable lists the products with whether any order holds them.
func EverSoldTable(p *models.Product) *table.Table {
	return table.New(
		table.NewExistsTextColumn(&p.OrderItems).Label("Ever sold"),
	)
}

//#endregion tables/relationship-columns/5

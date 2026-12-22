package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/relationship-columns/4

// EverSoldTable lists the products with whether any order holds them.
func EverSoldTable(p *models.Product) *table.Table {
	return table.New(
		table.NewExistsTextColumn(&p.OrderItems).Label("Ever sold"),
	)
}

//#endregion tables/relationship-columns/4

//#region tables/relationship-columns/join-row

// TagsTable lists a product's tags in its relation manager, with whether the
// team chose each.
func TagsTable(t *models.Tag) *table.Table {
	return table.New(
		table.NewTextColumn(&t.Name),
		table.NewJoinRowTextColumn(func(l *models.ProductTag) *bool { return &l.Curated }).Label("Chosen by the team"),
	)
}

//#endregion tables/relationship-columns/join-row

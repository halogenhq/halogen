package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/saved-views/views

// OrdersTable lets the team search and sort the orders, then keep the
// result as a view.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
		table.NewTextColumn(&o.ShippingCountry).Label("Ships to").Sortable(),
		table.NewTextColumn(&o.Total).Money("USD").Sortable(),
	)
}

//#endregion tables/saved-views/views

package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/ternary-filter-1

// Shipped offers the shipped orders, or those that wait for the carrier.
func Shipped(o *models.Order) *table.TernaryFilter {
	return table.NewTernaryFilter(&o.ShippedAt).
		Label("Shipped").
		Placeholder("Shipped or not").
		TrueLabel("Shipped").
		FalseLabel("Not shipped yet")
}

//#endregion tables/filters/ternary-filter-1

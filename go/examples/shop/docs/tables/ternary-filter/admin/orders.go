// Package admin holds the samples of the Go edition's page "TernaryFilter"
// (docs/go/tables/ternary-filter.md) that a panel's package holds.
package admin

//#region tables/ternary-filter/1
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersTable lists the orders, which the team narrows to the shipped ones
// or to those still waiting for the carrier.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number).Searchable()).
		Filters(
			table.NewTernaryFilter(&o.ShippedAt).
				Label("Shipped").
				Placeholder("Shipped or not").
				TrueLabel("Shipped").
				FalseLabel("Not shipped yet"),
		)
}

//#endregion tables/ternary-filter/1

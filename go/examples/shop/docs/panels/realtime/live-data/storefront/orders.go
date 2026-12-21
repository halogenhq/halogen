// Package admin holds the orders list that follows the storefront's event for
// docs/panels/realtime.md.
package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/docs/panels/realtime/live-data/events"
	"shop/models"
)

//#region panels/realtime/live-data-3

// OrdersTable is the orders list, which takes the storefront's orders as
// they arrive.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number), table.NewTextColumn(&o.Status).Badge()).
		// Orders arrive from the storefront while the team works the list.
		LiveOnChannel[events.OrderPlaced]("storefront.orders")
}

//#endregion panels/realtime/live-data-3

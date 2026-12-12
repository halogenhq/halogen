// Package admin holds the orders list that follows the storefront's event
// of the Go edition's page "Keep lists, records and widgets live"
// (docs/go/realtime/live-data.md).
package admin

import (
	"halogenhq.dev/halogen/table"

	"shop/docs/realtime/live-data/events"
	"shop/models"
)

//#region realtime/live-data/3

// OrdersTable is the orders list, which takes the storefront's orders as
// they arrive.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number), table.NewTextColumn(&o.Status).Badge()).
		// Orders arrive from the storefront while the team works the list.
		LiveOnChannel[events.OrderPlaced]("storefront.orders")
}

//#endregion realtime/live-data/3

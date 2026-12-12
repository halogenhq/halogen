// Package events holds the storefront's event of the Go edition's page
// "Keep lists, records and widgets live" (docs/go/realtime/live-data.md).
package events

//#region realtime/live-data/2
import "go.laravel.com/broadcast"

// OrderPlaced is an order that a customer placed at the storefront's
// checkout.
type OrderPlaced struct {
	OrderID int64 `json:"order_id"`
}

// BroadcastOn puts the event on the storefront's private channel of orders.
func (OrderPlaced) BroadcastOn() []broadcast.Channel {
	return []broadcast.Channel{broadcast.Private("storefront.orders")}
}

//#endregion realtime/live-data/2

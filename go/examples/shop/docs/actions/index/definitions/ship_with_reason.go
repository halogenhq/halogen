package admin

import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	shop "shop/admin"
	"shop/models"
)

// ShipOrder hands an order to the carrier, or says who may.
type ShipOrder struct{ shop.MarkAsShipped }

//#region actions/index/denial-notification

// Definition tells a user who can't ship the order whom to ask.
func (ShipOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck).
		AuthorizationNotification().
		AuthorizationMessage("Ask the warehouse to ship this order.")
}

//#endregion actions/index/denial-notification

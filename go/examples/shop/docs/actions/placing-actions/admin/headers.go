package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region actions/index/resource-headers

// OrdersWithHeaders gives each page of the orders the actions its header
// shows.
func OrdersWithHeaders() *halogen.Resource[models.Order, models.User] {
	return orders().
		IndexHeaderActions(action.NewResourceAction(CancelStaleOrders{})).
		CreateHeaderActions(ShippingRates()).
		EditHeaderActions(EditHeader()...).
		ViewHeaderActions(action.NewRecordAction(MarkAsShipped{}), action.NewEditAction())
}

// ShippingRates opens the carrier's prices.
func ShippingRates() *action.ResourceURLAction {
	return action.NewResourceURLAction("Shipping rates").
		Icon(schema.IconTruck).
		URLFunc(func(context.Context, *models.User) (string, error) {
			return "https://carrier.example/rates", nil
		})
}

// EditHeader ships or deletes the order whose edit page is open.
func EditHeader() []action.Item {
	return []action.Item{action.NewRecordAction(MarkAsShipped{}), action.NewDeleteAction()}
}

//#endregion actions/index/resource-headers

// Package admin adds shipping to the list before Show an order.
package admin

//#region tutorial/actions/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"

	"shop/models"
)

// Orders offers shipping beside each order's menu.
func Orders() *halogen.Resource[models.Order, models.User] {
	orders := OrderList()
	orders.RecordActions(
		action.NewRecordAction(MarkAsShipped{}),
		action.NewActionGroup(action.NewEditAction(), action.NewDeleteAction()),
	)

	return orders
}

//#endregion tutorial/actions/3

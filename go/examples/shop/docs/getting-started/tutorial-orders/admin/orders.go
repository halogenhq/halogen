// Package admin shows an order before the shipping chapter.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"

	"shop/models"
)

// Orders offers a menu for each order.
func Orders() *halogen.Resource[models.Order, models.User] {
	orders := OrderPage()
	//#region getting-started/tutorial-orders/view-page-2
	orders.RecordActions(
		action.NewActionGroup(action.NewViewAction(), action.NewEditAction(), action.NewDeleteAction()),
	)
	//#endregion getting-started/tutorial-orders/view-page-2

	return orders
}

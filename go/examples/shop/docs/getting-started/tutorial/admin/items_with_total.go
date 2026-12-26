package admin

import (
	"halogenhq.dev/halogen"

	"shop/models"
)

// ItemsWithTotal keeps an order's total the sum of its lines.
func ItemsWithTotal() *halogen.RelationManager[models.Order, models.OrderItem, models.User] {
	return OrderItemsManager().
		//#region getting-started/tutorial-orders/view-page-9
		AfterCreate(updateTotal).
		AfterSave(updateTotal).
		AfterDelete(updateTotal)
	//#endregion getting-started/tutorial-orders/view-page-9
}

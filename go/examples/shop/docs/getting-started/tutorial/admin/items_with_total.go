package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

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

// ItemsOfOneOrder keeps the total too when a line changes at its own address,
// where a line stays with its order.
func ItemsOfOneOrder() *Resource[models.OrderItem] {
	return OrderItems().
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(
				//#region getting-started/tutorial-orders/view-page-10
				form.NewSelect(&i.OrderID).
					Relationship(&i.Order, &i.Order.Number).
					Label("Order").
					Searchable().
					Required().
					DisabledOn(schema.OperationEdit),
				//#endregion getting-started/tutorial-orders/view-page-10
				form.NewTextInput(&i.ProductID).Required(),
				form.NewTextInput(&i.Quantity).Required(),
				form.NewTextInput(&i.UnitPrice).Required(),
			)
		}).
		AfterCreate(updateTotal).
		AfterSave(updateTotal).
		AfterDelete(updateTotal)
}

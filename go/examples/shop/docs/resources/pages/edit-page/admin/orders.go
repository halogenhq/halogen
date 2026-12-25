package admin

import (
	"context"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

//#region resources/pages/edit-page-6

// LockedOrders is the customers' orders, whose edit page locks an order
// once it is delivered or cancelled.
func LockedOrders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewTextarea(&o.Notes).Rows(3),
			)
		}).
		FormLockedFunc(func(_ context.Context, order *models.Order) (string, error) {
			switch order.Status {
			case models.OrderStatusDelivered:
				return "This order was delivered, so it can't change.", nil
			case models.OrderStatusCancelled:
				return "This order was cancelled, so it can't change.", nil
			}
			return "", nil
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion resources/pages/edit-page-6

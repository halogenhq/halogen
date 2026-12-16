// Package admin holds the orders resource of the Go edition's page "Run code
// around a write" (docs/go/resources/lifecycle-hooks.md) whose edit page
// shows a shipment time that the order lacks.
package admin

//#region resources/lifecycle-hooks/4
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders starts the shipment time of an order that left without one at
// the time it was placed.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		MutateBeforeFill(func(_ context.Context, data *form.FormData[models.Order], order *models.Order) error {
			left := order.Status == models.OrderStatusShipped || order.Status == models.OrderStatusDelivered
			if left && order.ShippedAt == nil {
				data.Set(&data.Record().ShippedAt, &order.PlacedAt)
			}
			return nil
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20),
				form.NewDateTimePicker(&o.ShippedAt),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion resources/lifecycle-hooks/4

var panels = halogen.For[models.User]()

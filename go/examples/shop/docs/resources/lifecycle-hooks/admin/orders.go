package admin

//#region resources/lifecycle-hooks/3
import (
	"context"
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders dates an order that the form ships without a time.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		MutateBeforeCreate(func(_ context.Context, data *form.FormData[models.Order]) error {
			stampShipment(data)
			return nil
		}).
		MutateBeforeSave(func(_ context.Context, data *form.FormData[models.Order], _ *models.Order) error {
			stampShipment(data)
			return nil
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20),
				form.NewSelect(&o.CustomerID).Relationship(&o.Customer, &o.Customer.Name).Searchable().Required(),
				form.NewTextInput(&o.Total).Required().MinValue(0),
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
				form.NewToggleButtons(&o.Status).EnumOptions(models.OrderStatuses...),
				form.NewDateTimePicker(&o.ShippedAt),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

func stampShipment(data *form.FormData[models.Order]) {
	order := data.Record()
	status, _ := data.Get(&order.Status)
	shippedAt, sent := data.Get(&order.ShippedAt)
	if status == models.OrderStatusShipped && sent && shippedAt == nil {
		data.Set(&order.ShippedAt, new(time.Now()))
	}
}

//#endregion resources/lifecycle-hooks/3

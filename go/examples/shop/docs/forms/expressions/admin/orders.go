// Package admin holds the samples of the Go edition's page "Show, hide and
// disable fields" (docs/go/forms/expressions.md) that a panel's package
// holds.
package admin

//#region forms/expressions/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, whose form shows the ship date once the
// order has shipped, and requires it while the order is shipped.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			colors, icons := map[string]schema.Color{}, map[string]schema.Icon{}
			for _, status := range models.OrderStatuses {
				colors[string(status)], icons[string(status)] = status.Color(), status.Icon()
			}
			return form.New(
				form.NewTextInput(&o.Number).Prefix("#").Required().MaxLength(20),
				form.NewToggleButtons(&o.Status).
					EnumOptions(models.OrderStatuses...).
					Colors(colors).
					Icons(icons).
					Default(models.OrderStatusPending),
				form.NewDateTimePicker(&o.ShippedAt).
					VisibleWhen(form.Field(&o.Status).IsIn(models.OrderStatusShipped, models.OrderStatusDelivered)).
					RequiredWhen(form.Field(&o.Status).Eq(models.OrderStatusShipped)),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion forms/expressions/1

//#region forms/expressions/3

// CancelledNotesForm requires a note on a cancelled order.
func CancelledNotesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewTextarea(&o.Notes).
			Rows(3).
			RequiredWhen(form.Field(&o.Status).Eq(models.OrderStatusCancelled)).
			HelperText("Why the order was cancelled."),
	)
}

//#endregion forms/expressions/3

//#region forms/expressions/4

// LockedCountryForm keeps the shipping country of an order on its way.
func LockedCountryForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewTextInput(&o.ShippingCountry).
			Required().
			DisabledWhen(form.Field(&o.Status).IsIn(models.OrderStatusShipped, models.OrderStatusDelivered)),
	)
}

//#endregion forms/expressions/4

//#region forms/expressions/7

// PagesForm fixes the number and the customer once the order is placed, and
// shows the ship date on the edit and View pages of a shipped order.
func PagesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).
			Required().
			DisabledOn(schema.OperationEdit),
		form.NewSelect(&o.CustomerID).
			Relationship(&o.Customer, "name").
			DisabledOn(schema.OperationEdit),
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewDateTimePicker(&o.ShippedAt).
			HiddenOn(schema.OperationCreate).
			VisibleWhen(form.Field(&o.Status).Eq(models.OrderStatusShipped)),
	)
}

//#endregion forms/expressions/7

//#region forms/expressions/8

// ShippedPagesForm shows the ship date of a shipped order on the edit and
// View pages alone.
func ShippedPagesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewDateTimePicker(&o.ShippedAt).
			VisibleOn(schema.OperationEdit, schema.OperationView).
			VisibleWhen(form.Field(&o.Status).Eq(models.OrderStatusShipped)),
	)
}

//#endregion forms/expressions/8

//#region forms/expressions/9

// ClosedOrderForm locks the edit page of an order that was delivered or
// cancelled.
func ClosedOrderForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewTextInput(&o.Number).Required(),
	).DisabledWhen(form.Field(&o.Status).IsIn(models.OrderStatusDelivered, models.OrderStatusCancelled))
}

//#endregion forms/expressions/9

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)

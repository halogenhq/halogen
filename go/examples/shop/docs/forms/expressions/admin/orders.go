// Package admin holds the samples of the page "Conditional Fields"
// (docs/forms/conditional-fields.md) that a panel's package holds.
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/expressions/1

// ShippedForm shows the ship date once the order has shipped.
func ShippedForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewDateTimePicker(&o.ShippedAt).
			VisibleWhen(form.Field(&o.Status).IsIn(models.OrderStatusShipped, models.OrderStatusDelivered)),
	)
}

//#endregion forms/expressions/1

//#region forms/expressions/or-not

// NotesForm asks for notes on a gift or a parcel that leaves the country.
func NotesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.ShippingCountry),
		form.NewToggle(&o.GiftWrap),
		form.NewTextarea(&o.Notes).VisibleWhen(
			form.Field(&o.ShippingCountry).Eq("United States").
				Not().
				Or(form.Field(&o.GiftWrap).IsTrue()),
		),
	)
}

//#endregion forms/expressions/or-not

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

//#region forms/expressions/disabled-when

// LockedMethodForm keeps the shipping method of an order on its way.
func LockedMethodForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewSelect(&o.ShippingMethod).
			EnumOptions(models.ShippingMethodStandard, models.ShippingMethodExpress, models.ShippingMethodPickup).
			DisabledWhen(form.Field(&o.Status).IsIn(models.OrderStatusShipped, models.OrderStatusDelivered)),
	)
}

//#endregion forms/expressions/disabled-when

//#region forms/expressions/7

// PagesForm leaves the ship date out of the create page.
func PagesForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewDateTimePicker(&o.ShippedAt).
			HiddenOn(schema.OperationCreate).
			VisibleWhen(form.Field(&o.Status).Eq(models.OrderStatusShipped)),
	)
}

//#endregion forms/expressions/7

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

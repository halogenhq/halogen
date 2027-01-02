// Package admin holds the samples of the page "Layout" (docs/forms/layout.md)
// that arrange a form.
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

//#region forms/layout/compose-2

// ThreeColumns builds the order form.
func ThreeColumns(o *models.Order) *form.Form {
	return form.New(
		form.NewTextInput(&o.Number).Prefix("#").Required().ColumnSpan(1),
		form.NewTextInput(&o.Total).Prefix("$").Required().ColumnSpan(1),
		form.NewTextInput(&o.ShippingCountry).Required().ColumnSpan(1),
		form.NewTextarea(&o.Notes).Rows(3).ColumnSpanFull(),
	).Columns(3)
}

//#endregion forms/layout/compose-2

//#region forms/layout/compose-3

// ResponsiveContact builds the customer form.
func ResponsiveContact(c *models.Customer) *form.Form {
	return form.New(
		form.NewGrid().ResponsiveColumns(schema.NewResponsive(1).
			From(schema.ContainerSizeSM, 2).From(schema.ContainerSizeXL, 4)).
			Schema(
				form.NewTextInput(&c.Name).Required(),
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
				form.NewTextInput(&c.Country).Required(),
			),
	)
}

//#endregion forms/layout/compose-3

//#region forms/layout/compose-5

// Contact builds the customer form.
func Contact(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").InlineLabel().Schema(
			form.NewTextInput(&c.Email).Email().Required(),
			form.NewTextInput(&c.Phone).Tel(),
		),
	)
}

//#endregion forms/layout/compose-5

//#region forms/layout/compose-6

// NarrowForm builds the customer form.
func NarrowForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required(),
		form.NewTextInput(&c.Email).Email().Required(),
	).MaxWidth(schema.Width4XL)
}

//#endregion forms/layout/compose-6

//#region forms/layout/compose-7

// Contents builds the product form.
func Contents(p *models.Product) *form.Form {
	return form.New(
		form.NewSection("Details").Schema(form.NewTextInput(&p.Name).Required()),
		form.NewSection("Inventory").Schema(form.NewTextInput(&p.SKU).Label("SKU").Required()),
	).TableOfContents()
}

//#endregion forms/layout/compose-7

//#region forms/layout/visibility

// CostForm shows the prices to those who may see them, after creating.
func CostForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		form.NewGroup().
			HiddenOn(schema.OperationCreate).
			VisibleFor(policies.ViewProductCost).
			Schema(
				form.NewTextInput(&p.Cost).Prefix("$"),
				form.NewTextInput(&p.SalePrice).Prefix("$"),
			),
	)
}

//#endregion forms/layout/visibility

//#region forms/layout/lock

// ShippingForm keeps how an order ships once it has left.
func ShippingForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewSection("Shipping").
			DisabledWhen(form.Field(&o.Status).IsIn(models.OrderStatusShipped, models.OrderStatusDelivered)).
			Schema(
				form.NewSelect(&o.ShippingMethod).
					EnumOptions(models.ShippingMethodStandard, models.ShippingMethodExpress, models.ShippingMethodPickup),
				form.NewToggle(&o.GiftWrap),
			),
	)
}

//#endregion forms/layout/lock

// PricesForm leaves the prices of a product to an admin.
func PricesForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Name).Required(),
		//#region forms/layout/lock-for-users
		form.NewSection("Prices").
			EditableFor(policies.ViewProductCost).
			Schema(
				form.NewTextInput(&p.Price).Prefix("$"),
				form.NewTextInput(&p.SalePrice).Prefix("$"),
			),
		//#endregion forms/layout/lock-for-users
	)
}

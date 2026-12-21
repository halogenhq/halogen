package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/sections/2

// DescriptionForm says why the shop asks for a customer's contact details.
func DescriptionForm(c *models.Customer) *form.Form {
	return form.New(form.NewSection("Contact").
		Description("Where the shop reaches the customer about an order.").
		Schema(
			form.NewTextInput(&c.Email).Email(),
			form.NewTextInput(&c.Phone).Tel(),
		))
}

//#endregion forms/sections/2

//#region forms/sections/3

// IconForm marks the section with an envelope.
func IconForm(c *models.Customer) *form.Form {
	return form.New(form.NewSection("Contact").Icon(schema.IconMail).Schema(
		form.NewTextInput(&c.Email).Email(),
		form.NewTextInput(&c.Phone).Tel(),
	))
}

//#endregion forms/sections/3

//#region forms/sections/4

// AsideForm puts the heading and the description beside the fields.
func AsideForm(c *models.Customer) *form.Form {
	return form.New(form.NewSection("Contact").
		Description("Where the shop reaches the customer about an order.").
		Aside().
		Schema(
			form.NewTextInput(&c.Email).Email().Required().Unique(),
			form.NewTextInput(&c.Phone).Tel().MaxLength(32),
		))
}

//#endregion forms/sections/4

//#region forms/sections/5

// CompactForm fits the section into less room.
func CompactForm(c *models.Customer) *form.Form {
	return form.New(form.NewSection("Contact").Compact().Schema(
		form.NewTextInput(&c.Email).Email(),
		form.NewTextInput(&c.Phone).Tel(),
	))
}

//#endregion forms/sections/5

//#region forms/sections/6

// SecondaryForm sets the section back from the form's main content.
func SecondaryForm(c *models.Customer) *form.Form {
	return form.New(form.NewSection("Contact").Secondary().Schema(
		form.NewTextInput(&c.Email).Email(),
		form.NewTextInput(&c.Phone).Tel(),
	))
}

//#endregion forms/sections/6

//#region forms/sections/7

// CollapsibleForm lets the user fold the section.
func CollapsibleForm(c *models.Customer) *form.Form {
	return form.New(form.NewSection("Contact").Collapsible().Schema(
		form.NewTextInput(&c.Email).Email(),
		form.NewTextInput(&c.Phone).Tel(),
	))
}

//#endregion forms/sections/7

//#region forms/sections/8

// CollapsedForm starts with the section folded.
func CollapsedForm(c *models.Customer) *form.Form {
	return form.New(form.NewSection("Contact").Collapsed().Schema(
		form.NewTextInput(&c.Email).Email(),
		form.NewTextInput(&c.Phone).Tel(),
	))
}

//#endregion forms/sections/8

//#region forms/sections/9

// FieldsetForm frames the customer's contact details under one legend.
func FieldsetForm(c *models.Customer) *form.Form {
	return form.New(form.NewFieldset("Contact").Schema(
		form.NewTextInput(&c.Email).Email().Required().Unique(),
		form.NewTextInput(&c.Phone).Tel().MaxLength(32),
	))
}

//#endregion forms/sections/9

//#region forms/sections/10

// BorderlessForm keeps the legend without a line around the fields.
func BorderlessForm(c *models.Customer) *form.Form {
	return form.New(form.NewFieldset("Contact").WithoutBorder().Schema(
		form.NewTextInput(&c.Email).Email(),
		form.NewTextInput(&c.Phone).Tel(),
	))
}

//#endregion forms/sections/10

//#region forms/sections/11

// ShipmentForm asks for the day of the shipment once the order is shipped.
func ShipmentForm(o *models.Order) *form.Form {
	return form.New(
		form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...),
		form.NewGroup().
			VisibleWhen(form.Field(&o.Status).Eq(models.OrderStatusShipped)).
			Schema(form.NewDateTimePicker(&o.ShippedAt).Required()),
	)
}

//#endregion forms/sections/11

//#region forms/sections/12

// ColumnsForm puts the two fields in one row where they fit.
func ColumnsForm(c *models.Customer) *form.Form {
	return form.New(form.NewSection("Contact").Columns(2).Schema(
		form.NewTextInput(&c.Email).Email(),
		form.NewTextInput(&c.Phone).Tel(),
	))
}

//#endregion forms/sections/12

//#region forms/sections/13

// InlineLabelsForm puts each label beside its input.
func InlineLabelsForm(c *models.Customer) *form.Form {
	return form.New(form.NewSection("Contact").InlineLabel().Schema(
		form.NewTextInput(&c.Email).Email(),
		form.NewTextInput(&c.Phone).Tel(),
	))
}

//#endregion forms/sections/13

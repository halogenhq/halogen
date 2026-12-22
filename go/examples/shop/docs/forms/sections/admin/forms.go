// Package admin holds the samples of the page "Sections, Tabs & Wizards"
// (docs/forms/sections.md) that group fields under a heading.
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/sections/1

// ContactForm puts the contact details under a heading of their own.
func ContactForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").
			Description("Where the shop reaches the customer about an order.").
			Icon(schema.IconMail).
			Columns(2).
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

//#endregion forms/sections/1

//#region forms/sections/4

// AsideForm puts the heading and the description beside the fields.
func AsideForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").
			Description("Where the shop reaches the customer about an order.").
			Aside().
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

//#endregion forms/sections/4

//#region forms/sections/5

// CompactForm fits the section into less room.
func CompactForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").
			Compact().
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

//#endregion forms/sections/5

//#region forms/sections/6

// SecondaryForm sets the section back from the form's main content.
func SecondaryForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").
			Secondary().
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

//#endregion forms/sections/6

//#region forms/sections/7

// CollapsibleForm lets the user fold the section, and remembers it.
func CollapsibleForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").
			Collapsible().
			PersistCollapsed().
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

//#endregion forms/sections/7

//#region forms/sections/8

// CollapsedForm starts with the section folded.
func CollapsedForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewSection("Contact").
			Collapsed().
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

//#endregion forms/sections/8

//#region forms/sections/9

// FieldsetForm frames the contact details under one legend.
func FieldsetForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewFieldset("Contact").
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

//#endregion forms/sections/9

//#region forms/sections/10

// BorderlessForm keeps the legend without a line around the fields.
func BorderlessForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewFieldset("Contact").
			WithoutBorder().
			Schema(
				form.NewTextInput(&c.Email).Email().Required(),
				form.NewTextInput(&c.Phone).Tel(),
			),
	)
}

//#endregion forms/sections/10

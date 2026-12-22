// Package admin holds the samples of the page "Layout" (docs/forms/layout.md)
// about grids and rows.
package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/layout/grid-and-flex-1

// ContactForm puts the email and the phone side by side.
func ContactForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required(),
		form.NewGrid().Schema(
			form.NewTextInput(&c.Email).Email().Required(),
			form.NewTextInput(&c.Phone).Tel(),
		),
	)
}

//#endregion forms/layout/grid-and-flex-1

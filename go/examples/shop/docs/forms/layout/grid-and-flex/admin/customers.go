package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/layout/grid-and-flex-3

// CustomerForm gives the name a row of its own, and the email and the phone
// a column each below it.
func CustomerForm(c *models.Customer) *form.Form {
	return form.New(
		form.NewTextInput(&c.Name).Required().MaxLength(255),
		form.NewTextInput(&c.Email).Email().Required().ColumnSpan(1),
		form.NewTextInput(&c.Phone).Tel().ColumnSpan(1),
	).Columns(2)
}

//#endregion forms/layout/grid-and-flex-3

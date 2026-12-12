package admin

import (
	"halogenhq.dev/halogen/form"

	"shop/models"
)

//#region forms/field-basics/15

// UnmarkedNameForm requires the category's name without marking its label.
func UnmarkedNameForm(c *models.Category) *form.Form {
	return form.New(form.NewTextInput(&c.Name).Required().WithoutRequiredMark())
}

//#endregion forms/field-basics/15

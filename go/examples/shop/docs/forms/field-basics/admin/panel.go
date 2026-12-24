package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose pickers leave out the seconds.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region forms/field-basics/31
		FormDefaults(halogen.NewFormDefaults().WithoutTrim().WithoutSeconds().LiveValidation())
	//#endregion forms/field-basics/31
}

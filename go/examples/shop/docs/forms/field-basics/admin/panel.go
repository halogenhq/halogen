package admin

//#region forms/field-basics/31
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
		FormDefaults(halogen.NewFormDefaults().WithoutSeconds())
}

//#endregion forms/field-basics/31

var panels = halogen.For[models.User]()

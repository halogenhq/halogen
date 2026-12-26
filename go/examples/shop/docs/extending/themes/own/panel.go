// Package admin contains the examples for docs/customization/themes.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel links a stylesheet that the application writes by hand.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region extending/themes/own
		Stylesheet("/brand/theme.css")
	//#endregion extending/themes/own
}

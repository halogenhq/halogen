// Package admin contains the examples for docs/customization/themes.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel loads the theme that the application compiles.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region extending/themes/4
		Theme("/build/halogen/theme.css")
	//#endregion extending/themes/4
}

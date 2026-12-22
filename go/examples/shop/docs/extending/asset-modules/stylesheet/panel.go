// Package admin contains the examples for docs/customization/custom-components.md.
package admin

//#region extending/asset-modules/stylesheet
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel links the application's stylesheet from every page.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Stylesheet("/css/print.css")
}

//#endregion extending/asset-modules/stylesheet

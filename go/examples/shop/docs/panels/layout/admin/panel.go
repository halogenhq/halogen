// Package admin holds the panels/layout examples for Go Shop.
package admin

//#region panels/layout/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel configures the shop's admin area.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		MaxContentWidth(schema.Width6XL).
		SimplePageMaxContentWidth(schema.WidthMD).
		Sidebar(halogen.NewSidebar().Width("18rem").Breakpoint(schema.ScreenSizeMD))
}

//#endregion panels/layout/1

var panels = halogen.For[models.User]()

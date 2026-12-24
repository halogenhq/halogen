// Package admin sets the widths and sidebar breakpoint in
// docs/panels/appearance.md.
package admin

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
		//#region panels/branding/layout-1
		MaxContentWidth(schema.Width6XL).
		SimplePageMaxContentWidth(schema.WidthMD).
		Sidebar(halogen.NewSidebar().Width("18rem").Breakpoint(schema.ScreenSizeMD))
	//#endregion panels/branding/layout-1
}

var panels = halogen.For[models.User]()

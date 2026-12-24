// Package admin holds the dark, compact panel for docs/panels/appearance.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, dark until a member chooses otherwise.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/3
		DefaultThemeMode(schema.ThemeModeDark)
	//#endregion panels/branding/3
}

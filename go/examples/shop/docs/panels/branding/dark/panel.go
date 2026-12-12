// Package admin holds the dark, compact panel of the Go edition's page
// "Brand a panel" (docs/go/panels/branding.md).
package admin

//#region panels/branding/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, dark until a member chooses otherwise,
// with compact controls and rows.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		DefaultThemeMode(schema.ThemeModeDark).
		Density(schema.DensityCompact)
}

//#endregion panels/branding/3

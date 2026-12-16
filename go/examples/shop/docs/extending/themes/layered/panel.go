// Package admin holds the panel with a theme module, of the Go edition's
// page "Load a custom theme" (docs/go/extending/themes.md).
package admin

//#region extending/themes/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/docs/extending/themes/softtheme"
	"shop/models"
	"shop/policies"
)

// Panel wears the Soft theme with Shop's own blue.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		ThemePreset(softtheme.New()).
		Colors(halogen.NewColors().Primary("#1447e6"))
}

//#endregion extending/themes/2

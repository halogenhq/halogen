// Package admin holds the panel with its own blue and green for
// docs/panels/appearance.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel in its blue, with a green for what
// succeeded.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/colors-1
		Colors(halogen.NewColors().Primary("#3654d5").Success("oklch(0.58 0.15 150)"))
	//#endregion panels/branding/colors-1
}

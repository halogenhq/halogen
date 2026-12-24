// Package admin holds the panel that registers a teal beside its own colors for
// docs/panels/appearance.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel in its blue, with a teal that its
// components select as schema.CustomColor("teal").
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/colors-4
		Colors(halogen.NewColors().Primary("#3654d5").Register("teal", "#0d9488"))
	//#endregion panels/branding/colors-4
}

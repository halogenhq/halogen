// Package admin holds the panel with its primary color alone of the Go
// edition's page "Colors" (docs/go/panels/colors.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel in its blue.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		//#region panels/colors/3
		Colors(halogen.NewColors().Primary("#3654d5"))
	//#endregion panels/colors/3
}

// Package admin holds the panel with its own blue and green of the Go
// edition's page "Colors" (docs/go/panels/colors.md).
package admin

//#region panels/colors/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel in its blue, with a green for what
// succeeded.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Colors(halogen.NewColors().Primary("#3654d5").Success("oklch(0.58 0.15 150)"))
}

//#endregion panels/colors/1

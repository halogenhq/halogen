// Package admin holds the panel that registers a teal beside its own colors
// of the Go edition's page "Colors" (docs/go/panels/colors.md).
package admin

//#region panels/colors/4
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel in its blue, with a teal that its
// components select as schema.CustomColor("teal").
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Colors(halogen.NewColors().Primary("#3654d5").Register("teal", "#0d9488")).
		Resources(Products())
}

//#endregion panels/colors/4

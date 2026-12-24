// Package admin holds the panel with fonts of its own for
// docs/panels/appearance.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, which sets its text in Lexend and its
// code in IBM Plex Mono.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/branding/2
		Font(halogen.NewFont("Lexend").URL("/fonts/lexend.css")).
		MonoFont(halogen.NewFont("IBM Plex Mono").URL("/fonts/ibm-plex-mono.css"))
	//#endregion panels/branding/2
}

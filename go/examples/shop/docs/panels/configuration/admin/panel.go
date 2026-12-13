// Package admin holds the smallest panel of the Go edition's page "Panel
// configuration" (docs/go/panels/configuration.md).
package admin

//#region panels/configuration/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets the team in, and React draws its pages.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New())
}

//#endregion panels/configuration/1

// Package admin holds the smallest panel for docs/reference/panel-methods.md.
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
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New())
}

//#endregion panels/configuration/1

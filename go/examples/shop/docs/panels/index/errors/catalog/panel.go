// Package admin holds the panel that rewords the error page of a refused visit
// for docs/panels/index.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose error page for a refused visit
// tells the member whom to ask.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/index/errors-3
		Translations("en", []byte(`{
			"errors.descriptions.forbidden": "Ask an admin for access to this page."
		}`))
	//#endregion panels/index/errors-3
}

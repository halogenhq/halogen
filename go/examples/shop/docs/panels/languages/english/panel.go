// Package admin holds the panel that rewords an English message, of the Go
// edition's page "Translate a panel" (docs/go/panels/languages.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel tells the team that a record went to the shop.
func Panel() *halogen.Panel[models.User] {
	//#region panels/languages/4
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Translations("en", []byte(`{"resources.created": "Saved to the shop."}`))
	//#endregion panels/languages/4
}

// Package admin holds the panel that rewords an English message for
// docs/panels/languages.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel tells the team that a record went to the shop.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/languages/4
		Translations("en", []byte(`{"resources.created": "Saved to the shop."}`))
	//#endregion panels/languages/4
}

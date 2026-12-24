// Package admin holds the panel with its write defaults for
// docs/reference/panel-methods.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel writes in transactions and returns to the list after each create and
// save.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/configuration/2
		DatabaseTransactions().
		ResourceCreatePageRedirect(halogen.RedirectPageIndex).
		ResourceEditPageRedirect(halogen.RedirectPageIndex)
	//#endregion panels/configuration/2
}

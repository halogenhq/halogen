// Package admin holds the panel with its write defaults of the Go edition's
// page "Panel configuration" (docs/go/panels/configuration.md).
package admin

//#region panels/configuration/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel writes in transactions, returns to the list after each create and
// save, and asks before a user leaves unsaved changes.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		DatabaseTransactions().
		ResourceCreatePageRedirect(halogen.RedirectPageIndex).
		ResourceEditPageRedirect(halogen.RedirectPageIndex).
		UnsavedChangesAlerts()
}

//#endregion panels/configuration/2

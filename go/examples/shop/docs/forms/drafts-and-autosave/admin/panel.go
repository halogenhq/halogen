package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the admin panel, which lets the user leave a form with
// unsaved changes without asking.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region forms/drafts-and-autosave/2
		WithoutUnsavedChangesAlerts()
	//#endregion forms/drafts-and-autosave/2
}

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)

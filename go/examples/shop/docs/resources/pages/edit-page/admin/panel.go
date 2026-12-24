package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, whose create pages open the new record's
// View page and whose edit pages go back to the list.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region resources/pages/edit-page-2
		ResourceCreatePageRedirect(halogen.RedirectPageView).
		ResourceEditPageRedirect(halogen.RedirectPageIndex)
	//#endregion resources/pages/edit-page-2
}

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)

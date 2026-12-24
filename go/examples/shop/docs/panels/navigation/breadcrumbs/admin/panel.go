// Package admin holds the panel without breadcrumbs for
// docs/panels/navigation.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel leaves the breadcrumbs out of every page's header.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/navigation/breadcrumbs-1
		WithoutBreadcrumbs()
	//#endregion panels/navigation/breadcrumbs-1
}

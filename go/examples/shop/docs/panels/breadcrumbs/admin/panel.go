// Package admin holds the panel without breadcrumbs of the Go edition's page
// "Configure breadcrumbs" (docs/go/panels/breadcrumbs.md).
package admin

//#region panels/breadcrumbs/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel leaves the breadcrumbs out of every page's header.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		WithoutBreadcrumbs()
}

//#endregion panels/breadcrumbs/1

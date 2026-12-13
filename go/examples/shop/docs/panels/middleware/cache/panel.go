// Package admin holds the panel that sets private cache headers at each
// boundary, of the Go edition's page "Add panel middleware"
// (docs/go/panels/middleware.md).
package admin

//#region panels/middleware/3
import (
	"go.laravel.com/middleware"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets browsers keep its guests' pages only once they revalidate
// them, and its members' pages not at all.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Middleware(middleware.CacheHeaders{Private: true, NoCache: true}).
		AuthMiddleware(middleware.CacheHeaders{Private: true, NoStore: true})
}

//#endregion panels/middleware/3

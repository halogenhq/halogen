// Package admin holds the panel that sets private cache headers at each
// boundary for docs/panels/index.md.
package admin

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
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/index/middleware-3
		Middleware(middleware.CacheHeaders{Private: true, NoCache: true}).
		AuthMiddleware(middleware.CacheHeaders{Private: true, NoStore: true})
	//#endregion panels/index/middleware-3
}

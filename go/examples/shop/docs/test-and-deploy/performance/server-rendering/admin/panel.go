// Package admin holds the examples for docs/production/performance.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/react/ssr"

	"shop/models"
	"shop/policies"
)

// Panel renders its pages on the server where INERTIA_SSR is set.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region test-and-deploy/performance/server-rendering-panel
		SSR(ssr.Module())
	//#endregion test-and-deploy/performance/server-rendering-panel
}

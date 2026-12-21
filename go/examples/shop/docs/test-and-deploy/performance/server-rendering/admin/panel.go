// Package admin holds the examples for docs/test-and-deploy/performance.md.
package admin

//#region test-and-deploy/performance/server-rendering-panel
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel renders its pages on the server where INERTIA_SSR is set.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		SSR()
}

//#endregion test-and-deploy/performance/server-rendering-panel

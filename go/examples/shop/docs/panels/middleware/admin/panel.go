// Package admin holds the panel that times its requests, of the Go
// edition's page "Add panel middleware" (docs/go/panels/middleware.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/docs/panels/middleware/metrics"
	"shop/models"
	"shop/policies"
)

//#region panels/middleware/2

// Panel times every request of the panel, its login page's among them.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Middleware(metrics.Timing{})
}

//#endregion panels/middleware/2

// Package admin holds the panel that times its requests for
// docs/panels/index.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/docs/panels/index/middleware/metrics"
	"shop/models"
	"shop/policies"
)

// Panel times every request of the panel, its login page's among them.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/index/middleware-2
		Middleware(metrics.Timing{})
	//#endregion panels/index/middleware-2
}

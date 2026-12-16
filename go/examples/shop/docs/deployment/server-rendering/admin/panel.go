// Package admin holds a panel that renders its pages on the server, of the
// Go edition's page "Render pages on the server"
// (docs/go/deployment/server-rendering.md).
package admin

//#region deployment/server-rendering/panel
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

//#endregion deployment/server-rendering/panel

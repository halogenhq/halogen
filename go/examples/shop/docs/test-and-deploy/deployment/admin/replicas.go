package admin

import (
	"time"

	"go.laravel.com/middleware"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// PanelOnSlowReplicas reads from the primary for ten seconds after a write.
func PanelOnSlowReplicas() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region production/deployment/replicas
		Middleware(middleware.PreventStaleDatabaseReads{Window: 10 * time.Second})
	//#endregion production/deployment/replicas
}

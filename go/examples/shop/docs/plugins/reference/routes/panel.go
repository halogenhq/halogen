// Package admin holds the panel's own route of the Go edition's page
// "Plugin registration and lifecycle" (docs/go/plugins/reference.md).
package admin

//#region plugins/reference/14
import (
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

func status(*web.Request) *web.Response {
	return web.Text("ok")
}

// Panel answers /admin/stock-alerts/status for guests and members.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).Routes(func(route *routing.Router) {
		route.Get("/stock-alerts/status", status)
	})
}

//#endregion plugins/reference/14

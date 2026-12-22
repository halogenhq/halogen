// Package admin contains the examples for docs/extending/build-a-plugin.md.
package admin

//#region extending/build-a-plugin/reference-14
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
	return halogen.NewPanel("admin", policies.ViewPanel).Routes(func(route *routing.Router) {
		route.Get("/stock-alerts/status", status)
	})
}

//#endregion extending/build-a-plugin/reference-14

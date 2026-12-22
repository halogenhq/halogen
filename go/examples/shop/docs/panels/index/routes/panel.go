// Package admin holds the panel with a route of its own for
// docs/panels/index.md.
package admin

//#region panels/index/authenticated-routes
import (
	"strconv"

	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// pendingOrders is GET /admin/pending-orders: how many orders wait for their
// payment.
func pendingOrders(r *web.Request) *web.Response {
	pending, err := model.Query[models.Order]().WhereEq("status", models.OrderStatusPending).Count(r)
	if err != nil {
		return web.Fail(err)
	}

	return web.Text(strconv.Itoa(int(pending)))
}

func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		AuthenticatedRoutes(func(route *routing.Router) {
			route.Get("/pending-orders", pendingOrders)
		})
}

//#endregion panels/index/authenticated-routes

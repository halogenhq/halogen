package admin

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	shop "shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheLinkLeadsToTheOrdersEditPage(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = shop.Panel().AuthenticatedRoutes(func(route *routing.Router) {
			route.Get("/links/{order}", func(r *web.Request) *web.Response {
				order, err := model.Query[models.Order]().WhereEq("number", r.PathValue("order")).First(r)
				if err != nil {
					return web.Fail(err)
				}
				url, err := editOrder(r, &order)
				if err != nil {
					return web.Fail(err)
				}
				return web.Text(url)
			})
		})
	}))
	admin := client.Create(factories.User)
	order, err := model.Query[models.Order]().First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	link := client.ActingAs(&admin).Get("/admin/links/" + order.Number).AssertOK().Body
	if link != "http://example.com/admin/orders/"+order.Number+"/edit" {
		t.Errorf("the link is %s", link)
	}
}

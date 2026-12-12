// Package tests boots the samples of the Go edition's page "Add widgets to
// resource pages" (docs/go/resources/widgets.md) in Shop's panel.
package tests

import (
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	samples "shop/docs/resources/widgets/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheStockLevelsShowAboveTheProductsList(t *testing.T) {
	client := serve(t, samples.Products())
	staff := client.Create(factories.User.State(factories.Staff))
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	list := client.ActingAs(&staff).Get("/admin/products")
	levels := halogentest.StatsOverviewData[samples.StockLevels](t, list)
	if len(levels.Stats) != 3 || levels.Stats[1].Label != "Low on stock" {
		t.Errorf("the stock levels are %+v", levels.Stats)
	}
	halogentest.AssertWidgetHidden[samples.StockLevels](t, client.ActingAs(&staff).Get("/admin/products/"+product.Slug+"/edit"))
}

func TestOnlyTheAdminsSeeTheStockLevels(t *testing.T) {
	client := serve(t, samples.AdminProducts())
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))

	halogentest.AssertWidgetVisible[samples.StockLevels](t, client.ActingAs(&admin).Get("/admin/products"))
	halogentest.AssertWidgetHidden[samples.StockLevels](t, client.ActingAs(&staff).Get("/admin/products"))
}

func TestACustomersPagesCountTheirPaidOrders(t *testing.T) {
	client := serve(t, samples.Customers())
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	client.Create(factories.Order, func(o *models.Order) {
		o.CustomerID = order.CustomerID
		o.Status = models.OrderStatusCancelled
	})
	at := "/admin/customers/" + strconv.FormatInt(order.CustomerID, 10)

	for _, page := range []string{at, at + "/edit"} {
		orders := halogentest.StatsOverviewData[samples.CustomerOrders](t, client.ActingAs(&staff).Get(page))
		if string(orders.Stats[0].Value) != "1" {
			t.Errorf("%s counts %s orders, want the one paid", page, orders.Stats[0].Value)
		}
	}
	halogentest.AssertWidgetHidden[samples.CustomerOrders](t, client.ActingAs(&staff).Get("/admin/customers"))
}

// serve returns a client of Shop whose panel holds resources alone.
func serve(t *testing.T, resources ...halogen.AnyResource) *laraveltest.Client {
	t.Helper()

	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(resources...)
		options.Packages = []laravel.Package{react.New(), panel}
	}))
}

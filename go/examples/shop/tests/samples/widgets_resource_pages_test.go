package samples

import (
	"strconv"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	samples "shop/docs/widgets/dashboards/admin"
	"shop/models"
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

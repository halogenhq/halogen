package samples

import (
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/halogentest"

	shop "shop/admin"
	"shop/database/factories"
	tutorial "shop/docs/getting-started/tutorial-orders/admin"
	"shop/docs/getting-started/tutorial/admin"
	initial "shop/docs/getting-started/tutorial/set-up/admin"
	"shop/models"
)

func TestOrderPage(t *testing.T) {
	panel := initial.Panel().Resources(admin.Products(), admin.Categories(), admin.Customers(), tutorial.Orders(), admin.OrderItems())
	halogentest.AssertPanelBoots(t, panel)
}

func TestTheTotalOfAnOrderIsTheSumOfItsItems(t *testing.T) {
	client := serve(t, admin.OrderList().RelationManagers(admin.ItemsWithTotal()),
		shop.OrderItems(), shop.Customers(), shop.Products(), shop.Categories(), shop.Tags())
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	product := client.Create(factories.Product)
	browser := client.ActingAs(&staff).Client.WithoutRedirects()
	items := halogentest.NewRelationManager("/admin/orders/"+order.Number, "items")
	line := func(quantity int) map[string]any {
		return map[string]any{"product_id": product.ID, "quantity": quantity, "unit_price": "20.00"}
	}
	totals := func(want int64) {
		t.Helper()
		if saved := client.Find[models.Order](order.ID); !saved.Total.Equal(numeric.FromInt(want)) {
			t.Fatalf("the total is %s, want %d", saved.Total, want)
		}
	}

	items.Store(browser, line(2)).AssertFound()
	items.Store(browser, line(1)).AssertFound()
	totals(60)

	item, err := model.Query[models.OrderItem]().WhereEq("order_id", order.ID).WhereEq("quantity", 2).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	items.Update(browser, item.ID, line(5)).AssertFound()
	totals(120)

	items.CallAction(browser, item.ID, "delete", nil).AssertFound()
	totals(20)
}

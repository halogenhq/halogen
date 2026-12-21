package samples

import (
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/database/factories"
	repeater "shop/docs/forms/repeater/admin"
	scoping "shop/docs/users-and-access/authorization/scoping/admin"
	"shop/models"
	"shop/policies"
)

// The staff don't see an archived product, which an order's line that sold it keeps and no other line takes.
func TestALineKeepsTheProductThatTheStaffNoLongerSee(t *testing.T) {
	orders := panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		Form(repeater.ItemsForm).
		Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) })
	client := serve(t, orders, shop.OrderItems(), scoping.Products())
	staff := client.Create(factories.User.State(factories.Staff))
	line := client.Create(factories.OrderItem)
	order := client.Find[models.Order](line.OrderID)
	other := client.Create(factories.Product)
	for _, product := range []int64{line.ProductID, other.ID} {
		if _, err := db.Table("products").Where("id", "=", product).Update(client.Context(), db.Values{"status": models.ProductStatusArchived}); err != nil {
			t.Fatal(err)
		}
	}

	edit := "/admin/orders/" + order.Number + "/edit"
	browser := client.ActingAs(&staff).Client.From(edit)
	page := browser.Get(edit).AssertOK()
	input := halogentest.ReadFormPage(t, page).Submitted()
	item := input["items"].([]any)[0].(map[string]any)
	item["quantity"] = 3
	saves := halogentest.ResourceAt("/admin/orders").SubmittedFrom(t, page)
	saves.Update(t, browser, order.Number, input).AssertValid()
	if saved := client.Find[models.OrderItem](line.ID); saved.Quantity != 3 || saved.ProductID != line.ProductID {
		t.Fatalf("the line is %d of the product %d, want 3 of %d", saved.Quantity, saved.ProductID, line.ProductID)
	}

	input = halogentest.ReadFormPage(t, browser.Get(edit).AssertOK()).Submitted()
	input["items"].([]any)[0].(map[string]any)["product_id"] = other.ID
	saves.Update(t, browser, order.Number, input).AssertInvalid("items.0.product_id")
}

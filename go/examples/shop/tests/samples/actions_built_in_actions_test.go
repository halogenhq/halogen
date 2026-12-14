package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	builtin "shop/docs/actions/built-in-actions/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheBuiltInsCopyAndDeleteUnderThePolicies(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel()).
			Renderer(react.New()).
			DatabaseNotifications(shop.Notifications).
			Resources(builtin.OrderActions(shop.Orders()), builtin.ProductActions(shop.Products()), shop.Customers(), shop.OrderItems(), shop.Categories(), shop.Tags())
		options.Packages = []laravel.Package{react.New(), shop.Notifications, panel}
	}))
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	const products = "/admin/products"
	record := products + "/aria-wireless-headphones"
	halogentest.CallAction(client.ActingAs(&staff).Client.From(products), record, "replicate", nil).AssertForbidden()
	copied := halogentest.CallAction(client.ActingAs(&admin).Client.From(products).WithoutRedirects(), record, "replicate", nil)
	copied.AssertRedirect(products + "/aria-wireless-headphones-variant/edit")
	variant, err := model.Query[models.Product]().WhereEq("slug", "aria-wireless-headphones-variant").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if variant.SKU != "AUD-1001-V" || variant.Status != models.ProductStatusDraft || variant.Images != nil && len(variant.Images.V) > 0 {
		t.Fatalf("the variant is %+v", variant)
	}
	halogentest.CallAction(client.ActingAs(&admin).Client.From(products).WithoutRedirects(), record, "replicate", nil).AssertUnprocessable()

	order := client.Create(factories.Order)
	orders := client.ActingAs(&admin).Get("/admin/orders?search=" + order.Number).AssertOK()
	halogentest.AssertActionHasLabel(t, orders, "delete", "Delete order")
	halogentest.CallAction(client.ActingAs(&staff).Client.From("/admin/orders"), "/admin/orders/"+order.Number, "delete", nil).AssertForbidden()
	halogentest.CallAction(client.ActingAs(&admin).Client.From("/admin/orders"), "/admin/orders/"+order.Number, "delete", nil).AssertRedirect("/admin/orders")
	client.AssertModelMissing(&order)
}

package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/bootstrap"
	"shop/database/factories"
	sorting "shop/docs/tables/search/sort/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheSortsBoot(t *testing.T) {
	for name, r := range map[string]halogen.PanelResource[models.User]{
		"orders":  admin.Orders().Table(sorting.OrdersTable),
		"newest":  admin.Orders().Table(sorting.NewestFirst),
		"country": admin.Customers().Table(sorting.CustomersTable),
		"waiting": admin.Orders().Table(sorting.WaitingFirst),
		"shipped": admin.Orders().Table(sorting.ShippedFirst),
		"sku":     admin.Products().Table(sorting.SortCodes),
	} {
		t.Run(name, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, r)
		})
	}
}

func TestANamedSortNeedsItsFunction(t *testing.T) {
	options := bootstrap.Options()
	panel := admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).
		Renderer(react.New()).
		Resources(admin.Orders().NavigationGroup("").Table(sorting.Unordered))
	options.Packages = []laravel.Package{panel}
	_, err := laravel.New(options)
	const want = "laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's default sort, level 1, orders by waiting_first, which has no function: give it one with QueryFunc"
	if err == nil || err.Error() != want {
		t.Fatalf("expected %q, got %v", want, err)
	}
}

func TestTheOrdersStillToShipComeFirst(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).
			Renderer(react.New()).
			DatabaseNotifications(admin.Notifications).
			Resources(admin.Orders().Table(sorting.WaitingFirst), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff)
	first := func(query string) models.Order {
		number := browser.Get("/admin/orders" + query).AssertOK().Prop[string]("records.data.0.number")
		order, err := model.Query[models.Order]().WhereEq("number", number).First(client.Context())
		if err != nil {
			t.Fatal(err)
		}
		return order
	}
	if order := first(""); order.ShippedAt != nil {
		t.Fatalf("expected an order still to ship first, got #%s", order.Number)
	}
	if order := first("?sort=waiting_first"); order.ShippedAt == nil {
		t.Fatalf("expected a shipped order first in ascending order, got #%s", order.Number)
	}
}

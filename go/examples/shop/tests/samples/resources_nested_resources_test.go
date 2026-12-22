package samples

import (
	"context"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	shop "shop/admin"
	"shop/bootstrap"
	"shop/database/factories"
	nested "shop/docs/resources/relation-managers/nested-resources/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestAnOrdersLinesLiveUnderIt(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		orders, items := nested.OrdersWithItems()
		panel := shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).
			Renderer(react.New()).
			Resources(orders, items, shop.Products(), shop.Categories(), shop.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff)
	order, err := model.Query[models.Order]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	lines, err := model.Related[models.OrderItem](&order).Get(client.Context())
	if err != nil || len(lines) == 0 {
		t.Fatalf("the order has %d lines, %v", len(lines), err)
	}
	other, err := model.Query[models.Order]().Where("id", "!=", order.ID).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	base := "/admin/orders/" + order.Number + "/order-items"
	list := browser.Get(base).AssertOK().AssertProp("records.total", len(lines))
	list.AssertProp("subNavigation.2.label", "Items")
	list.LoadDeferredProps().AssertProp("subNavigationBadges./admin/orders/"+order.Number+"/order-items.label", strconv.Itoa(len(lines)))
	browser.Get(base + "/" + strconv.FormatInt(lines[0].ID, 10) + "/edit").AssertOK()
	browser.Get("/admin/orders/" + other.Number + "/order-items/" + strconv.FormatInt(lines[0].ID, 10) + "/edit").AssertNotFound()
	browser.Get("/admin/order-items").AssertNotFound()
}

func TestANestedSlugKeepsClearOfTheRecordsRoutes(t *testing.T) {
	options := bootstrap.Options()
	orders := nested.Orders()
	items := nested.OrderItems(orders).Slug("create")
	panel := shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).Resources(orders, items, shop.Products(), shop.Categories(), shop.Tags())
	options.Packages = []laravel.Package{panel}
	_, err := laravel.New(options)
	const want = "laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's create resource has the slug create, which a record's own path takes under its parent: give it another with Slug"
	if err == nil || err.Error() != want {
		t.Fatalf("expected %q, got %v", want, err)
	}
}

func TestANestedResourceCountsUnderItsParent(t *testing.T) {
	options := bootstrap.Options()
	orders := nested.Orders()
	items := nested.OrderItems(orders).NavigationBadgeFunc(func(context.Context, *models.User) (*schema.NavigationBadge, error) { return nil, nil })
	panel := shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).Resources(orders, items, shop.Products(), shop.Categories(), shop.Tags())
	options.Packages = []laravel.Package{panel}
	_, err := laravel.New(options)
	const want = "laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's order-items resource: a nested resource needs ParentNavigationBadgeFunc instead of NavigationBadgeFunc"
	if err == nil || err.Error() != want {
		t.Fatalf("expected %q, got %v", want, err)
	}
}

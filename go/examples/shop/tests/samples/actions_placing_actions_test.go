package samples

import (
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	placing "shop/docs/actions/placing-actions/admin"
	menu "shop/docs/actions/placing-actions/menu"
	packing "shop/docs/actions/placing-actions/warehouse"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestThePlacedActionsRunFromTheirPlaces(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		customers := shop.Customers()
		orders := placing.Orders(customers).IndexHeaderActions(action.NewResourceAction(placing.CancelStaleOrders{}))
		panel := completeOrders(halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
			Dashboards(placing.ShopDashboard()).
			Resources(orders, customers).
			UserMenuItems(navigation.NewActionMenuItem(action.NewUserMenuAction(placing.ChangeMyName{}))))
		options.Packages = []laravel.Package{panel, completeOrders(packing.Panel())}
	}))
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	now := date.Now(client.Context())
	stale := client.Create(factories.Order, func(o *models.Order) {
		o.Status = models.OrderStatusPending
		o.PlacedAt = now.AddDate(0, 0, -31)
	})
	recent := client.Create(factories.Order, func(o *models.Order) {
		o.Status = models.OrderStatusPending
		o.PlacedAt = now
	})
	soldOut := client.Create(factories.Product, func(p *models.Product) {
		p.Status = models.ProductStatusActive
		p.Stock = 0
	})
	browser := client.ActingAs(&admin).Client.WithoutRedirects()

	list := browser.Get("/admin/orders?search=" + recent.Number).AssertOK()
	open := halogentest.ReadList(t, list).RecordActionState(recent.Number, "open-customer")
	if open.URL == nil || !strings.HasSuffix(*open.URL, "/admin/customers/"+strconv.FormatInt(recent.CustomerID, 10)+"/edit") {
		t.Fatalf("the order's customer opens %v", open.URL)
	}
	halogentest.AssertHeaderActionHidden(t, client.ActingAs(&staff).Get("/admin/orders").AssertOK(), "cancel-stale-orders")

	halogentest.CallResourceAction(client.ActingAs(&staff).Client.From("/admin/orders"), "/admin/orders", "cancel-stale-orders", nil).AssertForbidden()
	client.AssertDatabaseHas("orders", db.Values{"id": stale.ID, "status": "pending"})
	halogentest.CallResourceAction(browser.From("/admin/orders"), "/admin/orders", "cancel-stale-orders", nil).AssertFound()
	client.AssertDatabaseHas("orders", db.Values{"id": stale.ID, "status": "cancelled"})
	client.AssertDatabaseHas("orders", db.Values{"id": recent.ID, "status": "pending"})

	browser.From("/admin").PostJSON("/admin/actions/archive-sold-out", map[string]any{}).AssertFound()
	client.AssertDatabaseHas("products", db.Values{"id": soldOut.ID, "status": "archived"})

	browser.From("/admin").PostJSON("/admin/user-menu/actions/change-my-name", map[string]any{"name": ""}).AssertInvalid("name")
	browser.From("/admin").PostJSON("/admin/user-menu/actions/change-my-name", map[string]any{"name": "Olivia Park"}).AssertFound()
	client.AssertDatabaseHas("users", db.Values{"id": admin.ID, "name": "Olivia Park"})

	warehouse := halogentest.ReadList(t, browser.Get("/warehouse/orders?search="+recent.Number).AssertOK())
	warehouse.AssertRecordActionVisible(recent.Number, "mark-as-shipped")
	warehouse.AssertRecordActionHidden(recent.Number, "delete")
}

func TestTheCatalogMenuBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Dashboards(menu.ShopDashboard()))
}

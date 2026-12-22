package samples

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	large "shop/docs/test-and-deploy/performance/large-tables/admin"
	"shop/models"
	"shop/policies"
)

func TestTheLargeTablesBoot(t *testing.T) {
	for name, r := range map[string]halogen.PanelResource[models.User]{
		"capped":  admin.Customers().Table(large.CappedCustomers),
		"keyset":  admin.Orders().Table(large.OrdersByKeyset),
		"trigram": admin.Customers().Table(large.CustomersByEmail),
		"lazy":    admin.Customers().Table(large.CustomersAfterThePage),
	} {
		t.Run(name, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, r)
		})
	}
}

func TestALazyTableKeepsToAListThatDoesntAppend(t *testing.T) {
	for name, c := range map[string]struct {
		resources []halogen.PanelResource[models.User]
		want      string
	}{
		"an infinite list": {
			[]halogen.PanelResource[models.User]{admin.Customers().Table(large.LazyAndInfinite)},
			"halogen: the admin panel's customers resource: its table: InfiniteScroll needs cursor pages loaded with the list: remove LazyLoaded or SimplePaginate",
		},
		"a relation manager": {
			[]halogen.PanelResource[models.User]{
				admin.Orders().RelationManagers(admin.OrderItemsManager().Table(large.LazyItems)),
				admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags(),
			},
			"halogen: the admin panel's orders resource's items relation manager: its table can't load its records after its tab: a relation manager's tab loads them as it opens. Remove LazyLoaded()",
		},
	} {
		t.Run(name, func(t *testing.T) {
			err := admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
				DatabaseNotifications(admin.Notifications).Resources(c.resources...).Check()
			if err == nil || !strings.Contains(err.Error(), c.want) {
				t.Fatalf("the boot error %v doesn't say %s", err, c.want)
			}
		})
	}
}

func TestTheCustomersListDefersItsRecords(t *testing.T) {
	client := client(t, admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(admin.Customers().Table(large.CustomersAfterThePage), admin.Orders(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags()))
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	page := client.ActingAs(&staff).Get("/admin/customers?search=" + customer.Email).AssertOK().AssertPropMissing("records")
	halogentest.ReadList(t, halogentest.LoadTable(t, page)).AssertCanSeeTableRecords(customer.ID)
}

// The query's later pages start after the first one's last order.
func TestTheOrdersPageByCursor(t *testing.T) {
	client := client(t, admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(admin.Orders().Table(large.OrdersByKeyset), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags()))
	staff := client.Create(factories.User.State(factories.Staff))
	page := client.ActingAs(&staff).Get("/admin/orders").AssertOK()
	if cursor := page.Prop[string]("records.next_cursor"); cursor == "" {
		t.Fatal("the first page names no next cursor")
	}
}

package samples

import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	performance "shop/docs/test-and-deploy/performance/admin"
	"shop/policies"
)

func TestTheTunedOrdersListBoots(t *testing.T) {
	halogentest.AssertResourceBoots(t, admin.Orders().Table(performance.OrderTable))
}

func TestTheOverviewComesWithThePageAndTheRevenueAfterIt(t *testing.T) {
	client := client(t, halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		DatabaseNotifications(admin.Notifications).Dashboards(performance.ShopDashboard()))
	user := client.Create(factories.User)
	page := client.ActingAs(&user).Get("/admin").AssertOK().
		AssertPropMissing("widget:revenue-per-week").
		AssertPropMissing("widget:orders-by-status")
	if page.Prop[any]("widget:shop-overview") == nil {
		t.Error("the overview waits for the page")
	}
	page.ReloadOnly("widget:revenue-per-week").AssertOK().AssertPropMissing("widget:shop-overview")
}

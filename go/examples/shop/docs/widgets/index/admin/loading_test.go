package admin

import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/models"
	"shop/policies"
)

var panels = halogen.For[models.User]()

func TestTheWidgetsLoadAsTheySay(t *testing.T) {
	halogentest.AssertPanelBoots(t, shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		Dashboards(
			panels.NewDashboard[struct{}]("").Widgets(ordersToShip(), revenuePerWeek()),
			panels.NewDashboard[struct{}]("revenue").Title("Revenue").Widgets(tallRevenue())).
		DatabaseNotifications(shop.Notifications).
		Resources(shop.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags()))
}

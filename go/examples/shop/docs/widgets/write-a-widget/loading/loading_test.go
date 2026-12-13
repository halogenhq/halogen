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

func TestTheWidgetsLoadAsTheySay(t *testing.T) {
	halogentest.AssertPanelBoots(t, halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
		Dashboards(halogen.NewDashboard[models.User, struct{}]("").Widgets(ordersToShip(), revenuePerWeek())).
		DatabaseNotifications(shop.Notifications).
		Resources(shop.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags()))
}

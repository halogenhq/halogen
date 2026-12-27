package admin

import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/policies"
)

func TestUsersArrangeTheHomeAndNotTheReports(t *testing.T) {
	halogentest.AssertPanelBoots(t, Dashboards(shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel))).Renderer(react.New()).
		Dashboards(ReportsDashboard()).
		DatabaseNotifications(shop.Notifications).
		Resources(shop.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags()))
}

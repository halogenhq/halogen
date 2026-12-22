package samples

import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	shop "shop/admin"
	live "shop/docs/panels/realtime/live-data/admin"
	badge "shop/docs/panels/realtime/live-data/badge"
	refresh "shop/docs/panels/realtime/live-data/refresh"
	storefront "shop/docs/panels/realtime/live-data/storefront"
	setup "shop/docs/panels/realtime/set-up/admin"
)

func TestTheLiveExamplesBoot(t *testing.T) {
	halogentest.AssertPanelBoots(t, setup.Panel().Resources(refresh.Orders()))
	halogentest.AssertPanelBoots(t, setup.Panel().Resources(badge.Orders()))
	halogentest.AssertPanelBoots(t, setup.Panel().
		Resources(refresh.Orders().Table(storefront.OrdersTable)).
		Dashboards(live.ShopDashboard()))
	halogentest.AssertResourceBoots(t, shop.Products().Table(live.ProductsTable))
}

// Package admin holds the widgets that a panel adds to its home dashboard, of
// the page "Dashboards" (docs/widgets/dashboards.md).
package admin

import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	stock "shop/docs/widgets/dashboards/admin"
	packing "shop/docs/widgets/dashboards/widgets"
	"shop/docs/widgets/index/policies"
	"shop/models"
)

//#region widgets/dashboards/panel-widget

// Stock adds the orders to pack and the stock levels to the home dashboard.
func Stock(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.Widgets(
		halogenwidgets.New(packing.OrdersToPack{}),
		halogenwidgets.New(stock.StockLevels{}).VisibleFor(policies.ViewRevenue),
	)
}

//#endregion widgets/dashboards/panel-widget

// ShopDashboard leaves out the stock levels that the panel adds.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	//#region widgets/dashboards/without-panel-widget
	return panels.NewDashboard[struct{}]("").
		Widgets(halogenwidgets.New(widgets.ShopOverview{})).
		WithoutPanelWidgets("stock-levels")
	//#endregion widgets/dashboards/without-panel-widget
}

var panels = halogen.For[models.User]()

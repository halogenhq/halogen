// Package admin holds the dashboard whose revenue the admins alone read, of
// the page "Dashboards and widgets" (docs/widgets/index.md).
package admin

import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/docs/widgets/index/policies"
	"shop/models"
)

//#region widgets/index/write-a-widget-6

// ShopDashboard shows the shop's figures, its revenue to the admins alone.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager().VisibleFor(policies.ViewRevenue),
			halogenwidgets.New(widgets.RevenuePerWeek{}).VisibleFor(policies.ViewRevenue),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

//#endregion widgets/index/write-a-widget-6

var panels = halogen.For[models.User]()

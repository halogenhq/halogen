// Package admin holds the dashboard whose revenue the admins alone read, of
// the Go edition's page "Write a widget" (docs/go/widgets/write-a-widget.md).
package admin

import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/docs/widgets/write-a-widget/policies"
	"shop/models"
)

//#region widgets/write-a-widget/6

// ShopDashboard shows the shop's figures, its revenue to the admins alone.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager().VisibleFor(policies.ViewRevenue),
			halogenwidgets.New(widgets.RevenuePerWeek{}).VisibleFor(policies.ViewRevenue),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

//#endregion widgets/write-a-widget/6

var panels = halogen.For[models.User]()

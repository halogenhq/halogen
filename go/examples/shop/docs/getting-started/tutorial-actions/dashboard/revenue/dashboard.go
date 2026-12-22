// Package admin holds the revenue step of the dashboard chapter.
package admin

//#region getting-started/tutorial-actions/dashboard-4
import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page: how the shop did over the last month.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
		)
}

//#endregion getting-started/tutorial-actions/dashboard-4

var panels = halogen.For[models.User]()

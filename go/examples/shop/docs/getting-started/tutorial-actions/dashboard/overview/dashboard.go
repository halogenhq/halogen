// Package admin holds the overview step of the dashboard chapter.
package admin

//#region getting-started/tutorial-actions/dashboard-2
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
		)
}

//#endregion getting-started/tutorial-actions/dashboard-2

var panels = halogen.For[models.User]()

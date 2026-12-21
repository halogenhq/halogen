package admin

//#region widgets/index/2
//#region widgets/dashboards/1
//#region getting-started/tutorial-actions/dashboard-6
import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page: how the shop did over the last
// month.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

//#endregion getting-started/tutorial-actions/dashboard-6

//#endregion widgets/dashboards/1
//#endregion widgets/index/2

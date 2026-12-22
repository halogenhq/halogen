package admin

//#region panels/realtime/live-data-6
import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page, whose overview and orders chart
// follow the orders.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager().Live[models.Order](),
			halogenwidgets.New(widgets.OrdersByStatus{}).Live[models.Order](),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
		)
}

//#endregion panels/realtime/live-data-6

var panels = halogen.For[models.User]()

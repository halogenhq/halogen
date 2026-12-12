package admin

//#region realtime/live-data/6
import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page, whose overview and orders chart
// follow the orders.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return halogen.NewDashboard[models.User, struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager().Live[models.Order](),
			halogenwidgets.New(widgets.OrdersByStatus{}).Live[models.Order](),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
		)
}

//#endregion realtime/live-data/6

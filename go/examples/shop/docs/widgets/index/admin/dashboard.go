package admin

import (
	"time"

	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

//#region widgets/index/write-a-widget-7

// ordersToShip refreshes as orders change, and every minute without a
// broadcast server.
func ordersToShip() *halogenwidgets.Item {
	return halogenwidgets.New(OrdersToShip{}).Live[models.Order]().Poll(time.Minute)
}

//#endregion widgets/index/write-a-widget-7

//#region widgets/index/write-a-widget-8

// revenuePerWeek serves its chart fresh for ten minutes, then stale while it
// recomputes, for the rest of the hour.
func revenuePerWeek() *halogenwidgets.Item {
	return halogenwidgets.New(widgets.RevenuePerWeek{}).Cache(10*time.Minute, time.Hour)
}

//#endregion widgets/index/write-a-widget-8

//#region widgets/index/placeholder-height

// tallRevenue holds 400 pixels for the chart while it loads.
func tallRevenue() *halogenwidgets.Item {
	return halogenwidgets.New(widgets.RevenuePerWeek{}).PlaceholderHeight(400)
}

//#endregion widgets/index/placeholder-height

// Package admin holds the widgets that keep current and cache their figures,
// of the Go edition's page "Write a widget"
// (docs/go/widgets/write-a-widget.md).
package admin

import (
	"time"

	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/docs/widgets/write-a-widget/widgets"
	"shop/models"
)

//#region widgets/write-a-widget/7

// ordersToShip refreshes as orders change, and every minute without a
// broadcast server.
func ordersToShip() *halogenwidgets.Item {
	return halogenwidgets.New(widgets.OrdersToShip{}).Live[models.Order]().Poll(time.Minute)
}

//#endregion widgets/write-a-widget/7

//#region widgets/write-a-widget/8

// revenuePerWeek serves its chart fresh for ten minutes, then stale while it
// recomputes, for the rest of the hour.
func revenuePerWeek() *halogenwidgets.Item {
	return halogenwidgets.New(widgets.RevenuePerWeek{}).Cache(10*time.Minute, time.Hour)
}

//#endregion widgets/write-a-widget/8

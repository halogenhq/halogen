// Package admin holds the orders' list with its chart above it, of the page
// "Dashboards and widgets" (docs/widgets/index.md).
package admin

import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

//#region widgets/index/write-a-widget-9

// Orders shows how the orders stand above their list alone.
func Orders() *halogen.Resource[models.Order, models.User] {
	return shopOrders().
		HeaderWidgets(halogenwidgets.New(widgets.OrdersByStatus{}).On(halogenwidgets.PageIndex))
}

//#endregion widgets/index/write-a-widget-9

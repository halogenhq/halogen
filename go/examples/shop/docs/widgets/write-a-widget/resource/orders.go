// Package admin holds the orders' list with its chart above it, of the Go
// edition's page "Write a widget" (docs/go/widgets/write-a-widget.md).
package admin

import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

//#region widgets/write-a-widget/9

// Orders shows how the orders stand above their list alone.
func Orders() *halogen.Resource[models.Order, models.User] {
	return shopOrders().
		HeaderWidgets(halogenwidgets.New(widgets.OrdersByStatus{}).On(halogenwidgets.PageIndex))
}

//#endregion widgets/write-a-widget/9

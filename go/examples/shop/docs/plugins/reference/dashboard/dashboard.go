// Package admin holds the home dashboard that leaves out a plugin's widget,
// of the Go edition's page "Plugin registration and lifecycle"
// (docs/go/plugins/reference.md).
package admin

//#region plugins/reference/10
import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page: how the shop did over the last
// month, without the plugin's count of the products that sold out.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		).
		WithoutPanelWidgets("out-of-stock")
}

//#endregion plugins/reference/10

var panels = halogen.For[models.User]()

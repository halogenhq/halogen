// Package admin holds the home dashboard of three columns on wide screens,
// of the Go edition's page "Build a dashboard"
// (docs/go/widgets/dashboards.md).
package admin

//#region widgets/dashboards/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page, one column wide until its
// container is 3xl, then three.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSize3XL, 3)).
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager(),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

//#endregion widgets/dashboards/2

var panels = halogen.For[models.User]()

// Package admin holds the home dashboards that set their columns, of the page "Dashboards" (docs/widgets/dashboards.md).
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
// container is lg, then three, two of which the revenue takes.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeLG, 3)).
		Widgets(
			halogenwidgets.New(widgets.RevenuePerWeek{}).ColumnSpan(2),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

//#endregion widgets/dashboards/2

var panels = halogen.For[models.User]()

//#region widgets/dashboards/responsive-spans

// WideDashboard is the panel's home page, whose revenue takes the row until
// there is room for three columns of it, and which leaves the statuses out of
// narrow screens.
func WideDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Columns(4).
		Widgets(
			halogenwidgets.New(widgets.RevenuePerWeek{}).ResponsiveColumnSpan(
				schema.NewResponsive(schema.ColumnSpanFull).From(schema.ContainerSize4XL, schema.NewColumnSpan(3)),
			),
			halogenwidgets.New(widgets.OrdersByStatus{}).VisibleFrom(schema.ContainerSizeMD),
		)
}

//#endregion widgets/dashboards/responsive-spans

// Package admin holds the dashboards that each user arranges, of the page "Dashboards" (docs/widgets/dashboards.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/dashboardlayouts"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

//#region widgets/dashboards/layouts

// Dashboards lets each user arrange the home page.
func Dashboards(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.
		Dashboards(ShopDashboard()).
		DashboardLayouts(dashboardlayouts.New("dashboard_layouts"))
}

//#endregion widgets/dashboards/layouts

//#region widgets/dashboards/hidden-by-default

// ShopDashboard is the panel's home page, which offers the orders by status.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
			halogenwidgets.New(widgets.OrdersByStatus{}).HiddenByDefault(),
		)
}

//#endregion widgets/dashboards/hidden-by-default

//#region widgets/dashboards/without-layouts

// ReportsDashboard is the same page for everyone.
func ReportsDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("reports").
		Title("Reports").
		Widgets(halogenwidgets.New(widgets.RevenuePerWeek{})).
		WithoutLayouts()
}

//#endregion widgets/dashboards/without-layouts

var panels = halogen.For[models.User]()

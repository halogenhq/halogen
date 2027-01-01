// Package admin holds the sales dashboard, whose filter chooses a period, of
// the page "Dashboards" (docs/widgets/dashboards.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/docs/widgets/dashboards/period/widgets"
	"shop/models"
)

var panels = halogen.For[models.User]()

// SalesDashboard is the shop's orders over the period that its filter
// chooses.
func SalesDashboard() *halogen.Dashboard[models.User, widgets.SalesFilters] {
	//#region widgets/dashboards/period-select
	return panels.NewDashboard[widgets.SalesFilters]("sales").
		Title("Sales").
		Filters(func(f *widgets.SalesFilters) *form.Form {
			return form.New(
				form.NewSelect(&f.Period).
					EnumOptions(widgets.PeriodWeek, widgets.PeriodMonth, widgets.PeriodQuarter).
					Label("Period").
					Placeholder("Last 30 days"),
			)
		}).
		Widgets(halogenwidgets.New(widgets.SalesOverview{}))
	//#endregion widgets/dashboards/period-select
}

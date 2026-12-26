// Package admin holds the reports dashboard with its filters, of the page
// "Dashboards" (docs/widgets/dashboards.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/docs/widgets/dashboards/filters/widgets"
	reports "shop/docs/widgets/dashboards/reports"
	"shop/models"
)

//#region widgets/dashboards/5

// ReportsDashboard is the shop's results over the days and the category
// that its filters choose.
func ReportsDashboard() *halogen.Dashboard[models.User, widgets.ReportFilters] {
	return panels.NewDashboard[widgets.ReportFilters]("reports").
		Title("Reports").
		VisibleFor(ReadReports).
		Filters(func(f *widgets.ReportFilters) *form.Form {
			return form.New(
				form.NewDateRangePicker(&f.From, &f.To).Label("Days"),
				form.NewSelect(&f.CategoryID).
					Relationship(&f.Category, &f.Category.Name).
					Label("Category").
					Placeholder("Every category"),
			).Columns(2)
		}).
		Widgets(
			halogenwidgets.New(widgets.DailyRevenue{}),
			halogenwidgets.New(widgets.StockLevels{}),
		)
}

//#endregion widgets/dashboards/5

// RememberedReports opens its filters from the header, and remembers them.
func RememberedReports() *halogen.Dashboard[models.User, widgets.ReportFilters] {
	//#region widgets/dashboards/filters-in-modal
	return ReportsDashboard().
		FiltersInModal().
		PersistFilters()
	//#endregion widgets/dashboards/filters-in-modal
}

// ReadReports lets the admins read the reports, as the reader's package holds it.
var ReadReports = reports.ReadReports

var panels = halogen.For[models.User]()

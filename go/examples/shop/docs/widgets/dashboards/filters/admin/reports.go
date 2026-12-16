// Package admin holds the reports dashboard with its filters, of the Go
// edition's page "Build a dashboard" (docs/go/widgets/dashboards.md).
package admin

//#region widgets/dashboards/5
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/docs/widgets/dashboards/filters/widgets"
	"shop/models"
)

// ReportsDashboard is the shop's results over the days and the category
// that its filters choose.
func ReportsDashboard() *halogen.Dashboard[models.User, widgets.ReportFilters] {
	return panels.NewDashboard[widgets.ReportFilters]("reports").
		Title("Reports").
		Filters(func(f *widgets.ReportFilters) *form.Form {
			return form.New(
				form.NewDateRangePicker(&f.From, &f.To).Label("Days"),
				form.NewSelect(&f.CategoryID).
					Relationship(&f.Category, "name").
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

var panels = halogen.For[models.User]()

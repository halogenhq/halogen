// Package admin holds the reports dashboard that only the admins read, of the
// page "Dashboards" (docs/widgets/dashboards.md).
package admin

//#region widgets/dashboards/3
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ReadReports lets the admins read the reports.
func ReadReports() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role != models.RoleAdmin {
			return auth.Deny("Only an admin reads the reports.")
		}

		return nil
	}
}

// ReportsDashboard is the shop's results, for the admins who run it.
func ReportsDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("reports").
		Title("Reports").
		NavigationLabel("Sales reports").
		NavigationIcon(schema.IconChartLine).
		NavigationGroup("Sales").
		NavigationSort(3).
		VisibleFor(ReadReports).
		Widgets(
			halogenwidgets.New(widgets.RevenuePerWeek{}),
			halogenwidgets.New(widgets.OrdersByStatus{}),
		)
}

//#endregion widgets/dashboards/3

var panels = halogen.For[models.User]()

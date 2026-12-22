package admin

//#region widgets/dashboards/8
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ReportsDashboard is the shop's results, whose header cancels the unpaid
// orders.
func ReportsDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("reports").
		Title("Reports").
		VisibleFor(ReadReports).
		HeaderActions(action.NewPageAction(CancelUnpaidOrders{})).
		Widgets(halogenwidgets.New(widgets.RevenuePerWeek{}))
}

//#endregion widgets/dashboards/8

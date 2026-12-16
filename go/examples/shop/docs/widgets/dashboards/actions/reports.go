package admin

//#region widgets/dashboards/8
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"

	"shop/models"
)

// ReportsDashboard is the shop's results, whose header cancels the unpaid
// orders.
func ReportsDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("reports").
		Title("Reports").
		HeaderActions(action.NewPageAction(CancelUnpaidOrders{}))
}

//#endregion widgets/dashboards/8

var panels = halogen.For[models.User]()

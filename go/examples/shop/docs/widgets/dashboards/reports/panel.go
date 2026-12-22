package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

//#region widgets/dashboards/register

// Dashboards adds the home page and the reports to the panel.
func Dashboards(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.Dashboards(ShopDashboard(), ReportsDashboard())
}

//#endregion widgets/dashboards/register

// ShopDashboard is Shop's own home page, as a reader's admin package holds it.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return shop.ShopDashboard()
}

package reading

//#region reference/panel-methods/lookup
import (
	"halogenhq.dev/halogen"

	"shop/admin/plugins"
	"shop/models"
)

// Reports names the reports that the shop can write: one for each resource,
// and the stock report.
func Reports(panel *halogen.Panel[models.User]) []string {
	var reports []string
	for _, resource := range panel.Info().Resources {
		reports = append(reports, resource.Slug)
	}
	if panel.HasPlugin[*plugins.StockAlerts]() {
		reports = append(reports, "low-stock")
	}

	return reports
}

//#endregion reference/panel-methods/lookup

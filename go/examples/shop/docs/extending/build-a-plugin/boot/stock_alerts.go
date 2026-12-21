// Package plugins contains the examples for docs/extending/build-a-plugin.md.
package plugins

//#region extending/build-a-plugin/reference-12
import (
	"fmt"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"

	"shop/models"
)

// StockAlerts counts every store's products, so it serves no panel whose
// products belong to stores.
type StockAlerts struct{}

func (StockAlerts) ID() string { return "stock-alerts" }

func (StockAlerts) Schema() int { return 1 }

func (StockAlerts) Register(*halogen.Panel[models.User]) {}

// Boot refuses a panel with tenants, and a threshold below one unit.
func (StockAlerts) Boot(app *laravel.Registrar, panel halogen.PanelInfo) error {
	if panel.HasTenancy() {
		return fmt.Errorf("the panel %s has tenants, and Stock alerts counts every store's products", panel.ID)
	}
	if threshold := app.Env().Int("STOCK_ALERTS_THRESHOLD", 10); threshold < 1 {
		return fmt.Errorf("STOCK_ALERTS_THRESHOLD is %d, but a product runs low below a number of units, such as 10", threshold)
	}

	return nil
}

//#endregion extending/build-a-plugin/reference-12

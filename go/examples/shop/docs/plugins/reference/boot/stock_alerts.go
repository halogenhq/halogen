// Package plugins holds the Stock alerts plugin's boot of the Go edition's
// page "Plugin registration and lifecycle" (docs/go/plugins/reference.md).
package plugins

//#region plugins/reference/12
import (
	"fmt"

	"halogenhq.dev/halogen"

	"shop/models"
)

// StockAlerts counts every store's products, so it serves no panel whose
// products belong to stores.
type StockAlerts struct{}

func (StockAlerts) ID() string { return "stock-alerts" }

func (StockAlerts) Schema() int { return 1 }

func (StockAlerts) Register(*halogen.Panel[models.User]) {}

// Boot refuses a panel with tenants.
func (StockAlerts) Boot(panel halogen.PanelInfo) error {
	if panel.HasTenancy() {
		return fmt.Errorf("the panel %s has tenants, and Stock alerts counts every store's products", panel.ID)
	}

	return nil
}

//#endregion plugins/reference/12

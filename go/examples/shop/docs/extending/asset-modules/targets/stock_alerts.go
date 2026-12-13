// Package plugins holds a plugin with a module for React and custom elements
// for the other renderers, of the Go edition's page "Register and serve
// asset modules" (docs/go/extending/asset-modules.md).
package plugins

//#region extending/asset-modules/5
import (
	"embed"
	"io/fs"

	"halogenhq.dev/halogen"

	"shop/models"
)

//go:embed all:stock_alerts/dist
var dist embed.FS

// bundle is the plugin's modules, which the panel serves at
// /vendor/stock-alerts/.
var bundle, _ = fs.Sub(dist, "stock_alerts/dist")

// react is the notice as a React component, which a React panel loads.
func react() *halogen.AssetModule {
	return halogen.NewEmbeddedAssetModule(halogen.RendererID("react"), "stock-alerts", bundle, "react/stock-alerts.js").
		Components("StockAlertsNotice").
		Schema(1)
}

// elements is the notice as a custom element, which a panel of any other
// renderer loads.
func elements() *halogen.AssetModule {
	return halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "stock-alerts", bundle, "stock-alerts.js").
		Components("StockAlertsNotice").
		Stylesheets("stock-alerts.css").
		Schema(1)
}

// StockAlerts ships its notice both ways.
type StockAlerts struct{}

// ID returns the plugin's ID.
func (StockAlerts) ID() string { return "stock-alerts" }

// Schema returns the schema version that its modules were built for.
func (StockAlerts) Schema() int { return 1 }

// Register adds both modules.
func (StockAlerts) Register(panel *halogen.Panel[models.User]) {
	panel.AssetModules(react(), elements())
}

//#endregion extending/asset-modules/5

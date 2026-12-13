// Package plugins holds the embedded asset module of the Go edition's page
// "Register and serve asset modules" (docs/go/extending/asset-modules.md).
package plugins

//#region extending/asset-modules/2
import (
	"embed"
	"io/fs"

	"halogenhq.dev/halogen"
)

//go:embed all:stock_alerts/dist
var dist embed.FS

// bundle is the module and the files it imports, which the panel serves at
// /vendor/stock-alerts/.
var bundle, _ = fs.Sub(dist, "stock_alerts/dist")

// module is the Stock alerts notice, as a custom element.
func module() *halogen.AssetModule {
	return halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "stock-alerts", bundle, "stock-alerts.js").
		Components("StockAlertsNotice").
		Stylesheets("stock-alerts.css").
		Schema(1)
}

//#endregion extending/asset-modules/2

// Package plugins holds the Stock alerts plugin as make:halogen-plugin
// writes it, of the Go edition's page "Build a plugin"
// (docs/go/plugins/build.md).
package plugins

//#region plugins/build/2
import (
	"embed"
	"io/fs"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//go:embed all:stock_alerts/dist
var stockAlertsDist embed.FS

// stockAlertsBundle is the plugin's asset module and the files it imports,
// which the panel serves at /vendor/stock-alerts/. fs.Sub fails only on a path
// that isn't valid, which this one is.
var stockAlertsBundle, _ = fs.Sub(stockAlertsDist, "stock_alerts/dist")

// StockAlerts is the Stock Alerts plugin, which adds its resources, pages,
// navigation items, render hooks and asset module to a panel under its ID.
// List it with `.Plugins(plugins.StockAlerts{})` on the panel.
type StockAlerts struct{}

// ID returns the plugin's ID, unique among the panel's plugins.
func (StockAlerts) ID() string { return "stock-alerts" }

// Schema returns the version of the schema that the bundle in
// stock_alerts/dist was built for, which its asset module lists too.
func (StockAlerts) Schema() int { return 1 }

// Register adds what the plugin brings to panel with the panel's own
// setters, such as Resources, CustomPages and RenderHooks.
func (StockAlerts) Register(panel *halogen.Panel[models.User]) {
	module := halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "stock-alerts", stockAlertsBundle, "stock-alerts.js").Schema(1)
	panel.
		RenderHooks(halogen.For[models.User]().NewRenderHook(schema.RenderHookSidebarNavEnd, "StockAlertsNotice").Props(StockAlertsNoticeProps{})).
		AssetModules(module.Components("StockAlertsNotice"))
}

// StockAlertsNoticeProps is what the StockAlertsNotice element receives as
// props, which resources/js/halogen/stock-alerts-notice.schema.json describes.
type StockAlertsNoticeProps struct{}

//#endregion plugins/build/2

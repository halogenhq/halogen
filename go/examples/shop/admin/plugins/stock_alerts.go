// Package plugins holds Shop's plugins: Stock alerts, which tells the admins,
// who keep the catalog, at the end of the sidebar how many active products
// run low on stock, and downloads their list to reorder them. A product may
// have a reorder point of its own, which the plugin keeps in its own table.
package plugins

//#region extending/build-a-plugin/3
import (
	"context"
	"embed"
	"encoding/csv"
	"fmt"
	"io"
	"io/fs"
	"strconv"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

//go:embed all:stock_alerts/dist
var stockAlertsDist embed.FS

// fs.Sub fails only on a path that isn't valid, which this one is.
var stockAlertsBundle, _ = fs.Sub(stockAlertsDist, "stock_alerts/dist")

// Settings are what the deployment decides of the plugin, which its Install
// reads from the environment.
type Settings struct {
	// Threshold is the number of units that an active product has fewer of
	// in stock when it runs low.
	Threshold int
}

// StockAlerts counts the products that run low on stock, at the end of the
// sidebar unless the panel places it elsewhere, for those who reorder them.
type StockAlerts struct {
	place schema.RenderHook
}

// New returns the plugin, which shows its notice at the end of the
// sidebar's navigation.
func New() *StockAlerts {
	return &StockAlerts{place: schema.RenderHookSidebarNavEnd}
}

// RenderHook shows the notice at place rather than at the end of the
// sidebar's navigation.
func (s *StockAlerts) RenderHook(place schema.RenderHook) *StockAlerts {
	s.place = place

	return s
}

// ID returns the plugin's ID.
func (*StockAlerts) ID() string { return "stock-alerts" }

// Schema returns the schema version that the bundle in stock_alerts/dist
// was built for, which its asset module lists too.
func (*StockAlerts) Schema() int { return 1 }

//#region reference/configuration/1

// Install reads the threshold from STOCK_ALERTS_THRESHOLD, 10 units unless
// the deployment sets it, and refuses to start with one that no product
// could run below.
func (*StockAlerts) Install(app *laravel.Registrar) error {
	threshold := app.Env().Int("STOCK_ALERTS_THRESHOLD", 10)
	if threshold < 1 {
		return fmt.Errorf("STOCK_ALERTS_THRESHOLD is %d, but a product runs low below a number of units, such as 10", threshold)
	}
	app.Services(&Settings{Threshold: threshold})

	return nil
}

//#endregion reference/configuration/1

// Register adds the notice, its download and the module that draws it.
func (s *StockAlerts) Register(panel *halogen.Panel[models.User]) {
	download := "halogen." + panel.ID() + ".stock-alerts.low-stock"
	panel.
		RenderHooks(halogen.For[models.User]().NewRenderHook(s.place, "StockAlertsNotice").
			PropsFunc(func(ctx context.Context, _ *models.User, _ halogen.HookPage) (any, error) {
				threshold := laravel.ServicesOf[*Settings](ctx).Threshold
				count, err := lowOnStock(threshold).Count(ctx)
				if err != nil {
					return nil, err
				}
				url, err := urls.Route(ctx, download)

				return NoticeProps{Count: count, Threshold: threshold, URL: url}, err
			}).
			VisibleFor(policies.CreateProduct)).
		AuthenticatedRoutes(func(route *routing.Router) {
			route.Get("/stock-alerts/low-stock", lowStock).Name("stock-alerts.low-stock")
		}).
		//#region extending/build-a-plugin/reorder-component
		AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "stock-alerts", stockAlertsBundle, "stock-alerts.js").
			Components("StockAlertsNotice", "StockAlertsReorderPoint").
			Stylesheets("stock-alerts.css").
			Schema(1))
	//#endregion extending/build-a-plugin/reorder-component
}

// NoticeProps is what the StockAlertsNotice element receives as props,
// which resources/js/halogen/stock-alerts-notice.schema.json describes.
type NoticeProps struct {
	// Count is how many active products run low.
	Count int `json:"count"`
	// Threshold is the number of units that they have fewer of.
	Threshold int `json:"threshold"`
	// URL is where their list downloads, as a CSV file.
	URL string `json:"url"`
}

// GET /admin/stock-alerts/low-stock, for an admin.
func lowStock(r *web.Request) *web.Response {
	if err := auth.Authorize(r, policies.CreateProduct()); err != nil {
		return web.Fail(err)
	}
	products, err := lowOnStock(laravel.ServicesOf[*Settings](r).Threshold).OrderBy("stock").Get(r)
	if err != nil {
		return web.Fail(err)
	}

	rows := [][]string{{"sku", "name", "stock"}}
	for _, product := range products {
		rows = append(rows, []string{product.SKU, product.Name, strconv.Itoa(product.Stock)})
	}

	return web.StreamDownload("low-stock.csv", func(w io.Writer) error {
		return csv.NewWriter(w).WriteAll(rows)
	}).WithHeader("Content-Type", "text/csv; charset=utf-8")
}

//#endregion extending/build-a-plugin/3

//#region extending/build-a-plugin/reorder-low-on-stock

// The active products with fewer units in stock than their reorder point, or
// than threshold for those without one.
func lowOnStock(threshold int) *model.Builder[models.Product] {
	return model.Query[models.Product]().
		WhereEq("status", models.ProductStatusActive).
		WhereRaw("stock < coalesce((select reorder_below from stock_alert_reorder_points where product_id = products.id), ?)", threshold)
}

//#endregion extending/build-a-plugin/reorder-low-on-stock

// ReorderPointModule returns the plugin's module alone, which draws a
// product's reorder point, for a panel of the docs' samples that lists Shop's
// products without the plugin. It is served under a namespace of its own, so
// that it runs beside Shop's own panel, whose plugin serves the module under
// stock-alerts.
func ReorderPointModule() *halogen.AssetModule {
	return halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "reorder-point", stockAlertsBundle, "stock-alerts.js").
		Components("StockAlertsReorderPoint").
		Schema(1)
}

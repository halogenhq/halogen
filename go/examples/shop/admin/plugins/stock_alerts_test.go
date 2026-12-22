package plugins_test

//#region extending/build-a-plugin/7
import (
	"os"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

const lowStock = "/admin/stock-alerts/low-stock"

// TestStockAlertsConforms boots the panel with the plugin and checks what
// it registers against the contract and its components' schemas.
func TestStockAlertsConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, admin.Panel(), "stock-alerts", os.DirFS("../../resources/js/halogen"))
}

// TestAdminsDownloadTheProductsThatRunLow downloads the active products
// with fewer than 10 units, fewest first: the seed's studio headphones and
// a product with 3, which only an admin may list.
func TestAdminsDownloadTheProductsThatRunLow(t *testing.T) {
	client := tests.New(t)
	low := client.Create(factories.Product, func(product *models.Product) {
		product.Status = models.ProductStatusActive
		product.Stock = 3
	})

	client.Client.WithoutRedirects().Get(lowStock).AssertRedirect("/admin/login")
	staff := client.Create(factories.User.State(factories.Staff))
	client.ActingAs(&staff).Get(lowStock).AssertForbidden()
	admin := client.Create(factories.User)
	download := client.ActingAs(&admin).Get(lowStock).AssertOK().
		AssertHeader("Content-Type", "text/csv; charset=utf-8").
		AssertDownload("low-stock.csv")
	if want := "sku,name,stock\n" + low.SKU + "," + low.Name + ",3\nAUD-1003,Studio Monitor Headphones,8\n"; download.Body != want {
		t.Fatalf("the download is %q, want %q", download.Body, want)
	}
}

// TestTheNoticeCountsTheProductsThatRunLow reads the notice's props on the
// dashboard, as its schema describes them.
func TestTheNoticeCountsTheProductsThatRunLow(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	schema, err := os.ReadFile("../../resources/js/halogen/stock-alerts-notice.schema.json")
	if err != nil {
		t.Fatal(err)
	}

	page := client.ActingAs(&admin).Get("/admin").AssertOK()
	props := halogentest.AssertRenderHookProps(t, page, "StockAlertsNotice", schema).(map[string]any)
	if props["count"] != 1.0 || props["threshold"] != 10.0 || props["url"] != "http://example.com/admin/stock-alerts/low-stock" {
		t.Fatalf("the notice's props are %v", props)
	}
}

//#endregion extending/build-a-plugin/7

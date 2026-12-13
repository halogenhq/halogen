// Package pages runs the stations of the Go edition's page "Integrate a
// custom page".
package pages

import (
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/pages/custom-pages/admin"
	query "shop/docs/pages/custom-pages/query"
	"shop/models"
	"shop/tests"
)

// stations is the asset module that registers the station's component.
var stations = fstest.MapFS{"scan-to-ship.js": {Data: []byte("export {};\n")}}

func TestThePackerShipsAScannedOrder(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = shop.Panel().CustomPages(admin.ScanToShipPage()).
			AssetModules(halogen.NewEmbeddedAssetModule(react.New(), "scan-to-ship", stations, "scan-to-ship.js").Pages("ScanToShip"))
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	order, err := model.Query[models.Order]().WhereEq("status", models.OrderStatusProcessing).First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	browser := client.ActingAs(&staff).Client
	page := browser.Get("/admin/scan-to-ship").AssertOK()
	shipURL := page.Prop[string]("props.shipUrl")
	shipped := browser.PostJSON(shipURL, map[string]string{"number": order.Number}).AssertOK().JSON[map[string]string]()
	if shipped["message"] != "Order #"+order.Number+" shipped." {
		t.Errorf("the station says %v", shipped)
	}
	browser.PostJSON(shipURL, map[string]string{"number": "nope"}).AssertNotFound()
	browser.PostJSON(shipURL, map[string]string{}).AssertUnprocessable()
	_ = query.ScanToShipPage()
}

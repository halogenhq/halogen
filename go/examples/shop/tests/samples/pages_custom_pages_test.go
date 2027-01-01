package samples

import (
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/panels/pages/custom-pages/admin"
	query "shop/docs/panels/pages/custom-pages/query"
	"shop/docs/panels/pages/own-html/handlers"
	"shop/models"
	"shop/tests"
)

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
	page := browser.Get("/admin/scan-to-ship").AssertOK().AssertProp("title", "Scan to ship")
	halogentest.ReadPage[schema.HostPageProps](t, page)
	shipURL := page.Prop[string]("props.shipUrl")
	shipped := browser.PostJSON(shipURL, map[string]string{"number": order.Number}).AssertOK().JSON[map[string]string]()
	if shipped["message"] != "Order #"+order.Number+" shipped." {
		t.Errorf("the station says %v", shipped)
	}
	browser.PostJSON(shipURL, map[string]string{"number": "nope"}).AssertNotFound()
	browser.PostJSON(shipURL, map[string]string{}).AssertUnprocessable()
	_ = query.ScanToShipPage()
}

func TestALoginToThePanelOpensAPageOfHTMLBesideIt(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Routes.Web = handlers.Web
		o.Middleware = func(m *laravel.Middleware, _ *config.Config) {
			m.Web.Append(auth.Session[models.User]{})
		}
	}))
	user := client.Create(factories.User)
	browser := client.Client.WithoutRedirects()

	browser.NewBrowser().GetJSON("/packing-board").AssertUnauthorized()
	browser.PostJSON("/admin/login", map[string]any{"email": user.Email, "password": "password"}).AssertFound()
	page := browser.Get("/packing-board").AssertOK().AssertSee("Packing board")
	if policy := page.Header.Get("Content-Security-Policy"); policy != "" {
		t.Errorf("the page has the policy %s", policy)
	}
}

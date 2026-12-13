// Package reference boots the examples of the Go edition's page "Plugin
// registration and lifecycle" and reads the errors it quotes.
package reference

import (
	"os"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/bootstrap"
	"shop/database/factories"
	banner "shop/docs/plugins/reference/banner"
	boot "shop/docs/plugins/reference/boot"
	dashboard "shop/docs/plugins/reference/dashboard"
	links "shop/docs/plugins/reference/links"
	reading "shop/docs/plugins/reference/reading"
	routes "shop/docs/plugins/reference/routes"
	"shop/docs/plugins/reference/statuslink"
	supplier "shop/docs/plugins/reference/supplier"
	widgets "shop/docs/plugins/reference/widgets"
	tenants "shop/docs/tenancy/set-up/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New())
}

// failure returns the problem that panel's Check reports.
func failure(t *testing.T, panel *halogen.Panel[models.User]) string {
	t.Helper()
	err := panel.Check()
	if err == nil {
		t.Fatal("the panel booted")
	}
	t.Log(err)

	return err.Error()
}

// start returns what the application's start fails with once it lists
// panel.
func start(t *testing.T, panel *halogen.Panel[models.User]) string {
	t.Helper()
	t.Setenv("APP_ENV", "testing")
	if os.Getenv("DATABASE_URL") == "" {
		t.Setenv("DATABASE_URL", "sqlite::memory:")
	}
	options := bootstrap.Options()
	options.Packages = append(options.Packages, panel)
	_, err := laravel.New(options)
	if err == nil {
		t.Fatal("the application started")
	}
	t.Log(err)

	return err.Error()
}

func assertSays(t *testing.T, message, want string) {
	t.Helper()
	if !strings.Contains(message, want) {
		t.Errorf("the error doesn't say %q:\n%s", want, message)
	}
}

func TestTheExamplesBoot(t *testing.T) {
	halogentest.AssertPanelBoots(t, links.Panel())
	halogentest.AssertPanelBoots(t, panel().Plugins(&reading.CatalogLinks{Group: "Catalog"}))
	halogentest.AssertPanelBoots(t, panel().Plugins(banner.New[models.User](), statuslink.New[models.User]()))
	halogentest.AssertPanelBoots(t, shop.Panel().Plugins(supplier.SupplierCatalog{}))
	halogentest.AssertPanelBoots(t, panel().Dashboards(dashboard.ShopDashboard()).Plugins(widgets.StockAlerts{}))
	halogentest.AssertPanelBoots(t, routes.Panel().Renderer(react.New()))
}

func TestTheStorefrontLinkReadsTheDeployment(t *testing.T) {
	client := tests.New(t, laraveltest.Env(map[string]string{"STOREFRONT_URL": "https://store.example"}), laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = links.Panel()
	}))
	admin := client.Create(factories.User)
	client.ActingAs(&admin).Get("/admin").AssertOK().
		AssertProp("panel.navigation.0.label", "Catalog").
		AssertProp("panel.navigation.0.items.0.url", "https://store.example")
}

func TestThePluginsGroupKeepsThePanelsIconAndPlace(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = shop.Panel().Plugins(supplier.SupplierCatalog{})
	}))
	admin := client.Create(factories.User)
	page := client.ActingAs(&admin).Get("/admin").AssertOK().
		AssertProp("panel.navigation.2.label", "Catalog").
		AssertProp("panel.navigation.2.icon", "store").
		AssertProp("panel.navigation.2.items.3.label", "Supplier catalog")
	if policy := page.Header.Get("Content-Security-Policy"); !strings.Contains(policy, "https://images.supplier.example") {
		t.Errorf("the policy doesn't allow the supplier's images: %s", policy)
	}
}

func TestPluginOfFailsWithoutThePlugin(t *testing.T) {
	client := tests.New(t)
	_, err := halogen.PluginOf[*reading.CatalogLinks](client.Context())
	if err == nil {
		t.Fatal("found a plugin that no panel lists")
	}
	t.Log(err)
	assertSays(t, err.Error(), "no panel of the application has a plugin of type *plugins.CatalogLinks")
}

func TestThePanelRefusesASettingThatAPluginSetsToo(t *testing.T) {
	message := failure(t, panel().Colors(halogen.NewColors().Primary("#3654d5")).Plugins(midnight{}))
	assertSays(t, message, "it sets Colors, which the panel sets as well")
}

func TestTheHomeDashboardLeavesOutOnlyThePanelsWidgets(t *testing.T) {
	message := failure(t, panel().Dashboards(dashboard.ShopDashboard()))
	assertSays(t, message, "leaves out the widget out-of-stock, which the panel's Widgets don't add")
}

func TestAPluginListedTwiceStopsTheBoot(t *testing.T) {
	message := failure(t, panel().Dashboards(shop.ShopDashboard()).Plugins(widgets.StockAlerts{}, widgets.StockAlerts{}))
	assertSays(t, message, "is added twice")
}

func TestAPluginsResourceSaysWhoseItsRecordsAre(t *testing.T) {
	message := failure(t, tenants.Panel().Plugins(catalogTags{}))
	assertSays(t, message, "doesn't say which tenant owns its records")
}

func TestStockAlertsRefusesAPanelWithTenants(t *testing.T) {
	assertSays(t, start(t, tenants.Panel().Plugins(boot.StockAlerts{})), "has tenants, and Stock alerts counts every store's products")
}

func TestASuiteInstallsThePluginsItLists(t *testing.T) {
	installed := 0
	tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = shop.Panel().Plugins(suite{&part{installed: &installed}})
	}))
	if installed == 0 {
		t.Fatal("the suite's part didn't install")
	}
}

// suite lists its part, as a suite of plugins does.
type suite struct{ part *part }

func (suite) ID() string { return "suite" }

func (suite) Schema() int { return 1 }

func (s suite) Register(panel *halogen.Panel[models.User]) {
	panel.Plugins(s.part)
}

// part counts its installs.
type part struct{ installed *int }

func (*part) ID() string { return "part" }

func (*part) Schema() int { return 1 }

func (*part) Register(*halogen.Panel[models.User]) {}

func (p *part) Install(*laravel.Registrar) error {
	*p.installed++

	return nil
}

// midnight is a theme plugin that sets the panel's colors.
type midnight struct{}

func (midnight) ID() string { return "midnight-theme" }

func (midnight) Schema() int { return 1 }

func (midnight) Register(panel *halogen.Panel[models.User]) {
	panel.Colors(halogen.NewColors().Primary("#1e1b4b"))
}

// catalogTags adds the catalog's tags, which say nothing of the stores
// that own them.
type catalogTags struct{}

func (catalogTags) ID() string { return "catalog-tags" }

func (catalogTags) Schema() int { return 1 }

func (catalogTags) Register(panel *halogen.Panel[models.User]) {
	panel.Resources(shop.Tags())
}

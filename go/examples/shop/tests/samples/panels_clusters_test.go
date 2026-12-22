package samples

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/panels/navigation/clusters/admin"
	counts "shop/docs/panels/navigation/clusters/counts"
	placed "shop/docs/panels/navigation/clusters/placed"
	"shop/docs/panels/navigation/clusters/plugins"
	subnav "shop/docs/panels/navigation/clusters/subnav"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func catalogPanel() *halogen.Panel[models.User] {
	return shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
		Resources(admin.Products(), admin.Categories(), shop.Tags()).
		Plugins((&plugins.LowStock{}).Cluster(admin.CatalogCluster))
}

func TestTheCatalogServesItsMembersUnderItsPath(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = catalogPanel()
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	admin := client.Create(factories.User)
	browser := client.ActingAs(&staff).Client.WithoutRedirects()
	browser.Get("/admin/catalog").AssertRedirect("/admin/catalog/products")
	browser.Get("/admin/catalog/low-stock").AssertForbidden()
	client.ActingAs(&admin).Get("/admin/catalog/low-stock").AssertOK()
	client.ActingAs(&staff).Get("/admin/catalog/products").AssertOK().
		AssertProp("resource.breadcrumbs.0.title", "Catalog").
		AssertProp("panel.navigation.0.items.0.label", "Catalog")
}

func TestTheStockCountJoinsTheCatalog(t *testing.T) {
	halogentest.AssertPanelBoots(t, catalogPanel().CustomPages(admin.StockCountPage()).
		AssetModules(halogen.NewAssetModule(react.New(), "/build/halogen-extensions/extensions.js").Pages("StockCount")))
}

func TestTheSubNavigationAndCountsPanelsBoot(t *testing.T) {
	halogentest.AssertPanelBoots(t, subnav.Panel())
	halogentest.AssertPanelBoots(t, placed.Panel())
	halogentest.AssertPanelBoots(t, shop.ForProducts(counts.Panel()).Resources(admin.Categories(), shop.Tags()))
}

func TestTheBootRefusesAHomeDashboardInAClusterAndTwoClustersAtOneSlug(t *testing.T) {
	for _, tc := range []struct {
		panel *halogen.Panel[models.User]
		want  string
	}{
		{shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
			Dashboards(shop.ShopDashboard().Cluster(admin.CatalogCluster)), "a home dashboard cannot join a cluster"},
		{shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
			Resources(admin.Products(), shop.Categories().Cluster(halogen.NewCluster("Catalog")), shop.Tags()), "share the slug"},
		{shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
			Resources(shop.Products().Cluster(halogen.NewCluster("Catalog").Slug("Catalog")), shop.Categories(), shop.Tags()),
			`halogen: the admin panel's cluster "Catalog" has the slug "Catalog", which isn't in kebab case: set one with Slug, such as "catalog"`},
	} {
		err := tc.panel.Check()
		if err == nil || !strings.Contains(err.Error(), tc.want) {
			t.Errorf("the boot error %v doesn't say %q", err, tc.want)
		}
		t.Log(err)
	}
}

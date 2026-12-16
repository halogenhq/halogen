package samples

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/extending/custom-components/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestThePanelBootsWithEachStockComponent(t *testing.T) {
	for name, products := range map[string]*halogen.Resource[models.Product, models.User]{
		"field":            admin.Products(),
		"column and entry": admin.Products().Table(admin.StockTable).Infolist(admin.StockInfolist),
		"filter":           admin.Products().Table(admin.FilteredProducts),
		"layout":           admin.Products().Form(admin.PricesForm),
	} {
		t.Run(name, func(t *testing.T) {
			halogentest.AssertPanelBoots(t, admin.Panel().Resources(products))
		})
	}
}

func TestTheStockSliderKeepsWhatLiesBetweenItsThumbs(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
			Resources(admin.Products().Table(admin.FilteredProducts), shop.Categories(), shop.Tags()).
			AssetModules(halogen.NewEmbeddedAssetModule(react.New(), "stock-slider", elements, "elements.js").Components("StockStepper", "StockSlider"))
	}))
	user := client.Create(factories.User)
	stocked := func(stock int) models.Product {
		return client.Create(factories.Product, func(p *models.Product) { p.Name, p.Stock = "Shelf lamp", stock })
	}
	low, between, high := stocked(9), stocked(40), stocked(41)

	page := client.ActingAs(&user).Get("/admin/products?search=Shelf+lamp&filter[stock][min]=10&filter[stock][max]=40").AssertOK()
	halogentest.ReadList(t, page).AssertCanSeeTableRecords(between.Slug).AssertCanNotSeeTableRecords(low.Slug, high.Slug)
	every := client.ActingAs(&user).Get("/admin/products?search=Shelf+lamp&filter[stock][min]=ten").AssertOK()
	halogentest.ReadList(t, every).AssertCanSeeTableRecords(low.Slug, between.Slug, high.Slug)
}

func TestACustomFilterWithoutAQueryStopsTheBoot(t *testing.T) {
	err := admin.Panel().Resources(admin.Products().Table(func(p *models.Product) *table.Table {
		return table.New(table.NewTextColumn(&p.Name)).Filters(table.NewCustomFilter[admin.StockBounds]("stock", "StockSlider"))
	})).Check()
	if want := "the stock filter has no query: give it one with QueryFunc"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error %v doesn't say %s", err, want)
	}
}

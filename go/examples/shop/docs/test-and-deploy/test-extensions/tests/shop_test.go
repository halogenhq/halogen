package tests

import (
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/docs/extending/custom-elements/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// The stepper's element draws nothing that the props' check reads.
var elements = fstest.MapFS{"elements.js": {Data: []byte("export {};\n")}}

// products edits a product's name, and its stock with the stepper.
func products() *shop.Resource[models.Product] {
	return shop.Products().
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required(), admin.StockStepper(&p.Stock))
		}).
		Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
}

// start returns Shop with a panel whose product form holds the stock
// stepper, which the panel's asset module lists.
func start(t *testing.T) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).
			Resources(products(), shop.Categories(), shop.Tags()).
			AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "stock-stepper", elements, "elements.js").Components("StockStepper"))
	}))
}

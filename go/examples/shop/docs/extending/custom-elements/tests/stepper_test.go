// Package tests checks the stock stepper's props of the Go edition's page
// "Integrate custom elements" (docs/go/extending/custom-elements.md).
package tests

import (
	"os"
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/extending/custom-elements/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// products edits a product's stock with the stepper.
func products() *halogen.Resource[models.Product, models.User] {
	return shop.Products().
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required(), admin.StockStepper(&p.Stock))
		}).
		Table(func(p *models.Product) *table.Table { return table.New(table.NewTextColumn(&p.Name)) })
}

// elements is the module that registers the stepper's element.
var elements = fstest.MapFS{"elements.js": {Data: []byte("export {};\n")}}

func TestTheStepperGetsTheStepItsSchemaDescribes(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
	schema, err := os.ReadFile("../../../../resources/js/halogen/stock-stepper.schema.json")
	if err != nil {
		t.Fatal(err)
	}
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
			Resources(products(), shop.Categories(), shop.Tags()).
			AssetModules(halogen.NewEmbeddedAssetModule(halogen.CustomElements{}, "stock-stepper", elements, "elements.js").Components("StockStepper"))
	}))
	user := client.Create(factories.User)
	page := client.ActingAs(&user).Get("/admin/products/aria-wireless-headphones/edit").AssertOK()
	halogentest.AssertCustomProps(t, "StockStepper", schema, page.Prop[any]("resource"))
}

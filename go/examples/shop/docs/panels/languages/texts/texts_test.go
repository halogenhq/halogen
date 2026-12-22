package admin

import (
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/lang"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/bootstrap"
	"shop/models"
	"shop/policies"
)

func TestTheTextsReadInTheRequestsLanguage(t *testing.T) {
	english := laraveltest.New(t, laravel.Options{Drivers: bootstrap.Options().Drivers, Translations: fstest.MapFS{"es.json": {Data: []byte(`{
		"SKU :code": "Referencia :code",
		":count units left": {"one": "Queda :count unidad", "other": "Quedan :count unidades"}
	}`)}}}).Context()
	spanish, product := lang.WithLocale(english, "es"), &models.Product{SKU: "SH-1"}
	for got, want := range map[string]string{
		lowStock(spanish, 1):                   "Queda 1 unidad",
		lowStock(spanish, 3):                   "Quedan 3 unidades",
		lowStock(english, 3):                   "3 units left",
		sku(spanish, product):                  "Referencia SH-1",
		labels(product, 1)[0].Message(english): "SKU SH-1",
		labels(product, 5)[1].Message(spanish): "Quedan 5 unidades",
	} {
		if got != want {
			t.Errorf("the text is %q, not %q", got, want)
		}
	}
	halogentest.AssertPanelBoots(t, admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New())).Resources(admin.Products().Table(productsTable), admin.Categories(), admin.Tags()))
}

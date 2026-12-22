package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	simple "shop/docs/resources/pages/simple-resources/admin"
	single "shop/docs/resources/pages/simple-resources/single"
	slide "shop/docs/resources/pages/simple-resources/slide"
	"shop/policies"
	"shop/tests"
)

func TestTheCategoriesEditInTheirListsModal(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(slide.SlideOver(simple.Categories()))
		options.Packages = []laravel.Package{panel}
	}))
	admin := client.Create(factories.User)
	browser := client.ActingAs(&admin).Client
	browser.Get("/admin/categories?create=1").AssertOK()
	browser.Get("/admin/categories?edit=1").AssertOK()
	browser.Get("/admin/categories/create").AssertNotFound()
	browser.Get("/admin/categories/1/edit").AssertNotFound()
}

func TestTheVariantsBoot(t *testing.T) {
	halogentest.AssertResourceBoots(t, simple.Categories().Table(single.CategoriesTable))
}

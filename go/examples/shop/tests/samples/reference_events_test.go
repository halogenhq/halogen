package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	soldout "shop/docs/reference/events/listeners"
	"shop/models"
	"shop/tests"
)

func TestSellingOutRemovesTheProductFromTheHomePage(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Listeners = append(o.Listeners, soldout.All...)
	}))
	admin := client.Create(factories.User)
	product := client.Create(factories.Product, func(p *models.Product) {
		p.Stock = 3
		p.Featured = true
	})
	browser := client.ActingAs(&admin).Client
	const list = "/admin/products"
	url := list + "/" + product.Slug + "/edit"
	for _, stock := range []int{1, 0} {
		edit := browser.Get(url).AssertOK()
		input := halogentest.ReadFormPage(t, edit).Submitted()
		input["stock"] = stock
		saved := halogentest.ResourceAt(list).SubmittedFrom(t, edit).Update(t, browser, product.Slug, input).AssertRedirect(url)
		halogentest.ReadFormPage(t, saved.AssertFlashMissing("conflict")).AssertHasNoFormErrors()
		halogentest.AssertNotified(t, saved, schema.StatusSuccess, "Product saved")
		client.AssertDatabaseHas("products", db.Values{"id": product.ID, "stock": stock, "featured": stock > 0})
	}
}

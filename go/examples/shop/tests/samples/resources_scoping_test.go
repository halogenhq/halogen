package samples

import (
	"net/url"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	scoping "shop/docs/users-and-access/authorization/scoping/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheStaffDontSeeTheArchivedProducts(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(scoping.Products())
		options.Packages = []laravel.Package{panel}
	}))
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	product, err := model.Query[models.Product]().First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if _, err := db.Table("products").Where("id", "=", product.ID).Update(client.Context(), db.Values{"status": models.ProductStatusArchived}); err != nil {
		t.Fatal(err)
	}
	record := "/admin/products/" + product.Slug + "/edit"
	client.ActingAs(&staff).Get(record).AssertNotFound()
	client.ActingAs(&admin).Get(record).AssertOK()
	list := "/admin/products?search=" + url.QueryEscape(product.Name)
	client.ActingAs(&staff).Get(list).AssertOK().AssertProp("records.total", 0)
	client.ActingAs(&admin).Get(list).AssertOK().AssertProp("records.total", 1)
}

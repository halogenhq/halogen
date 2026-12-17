package migrations

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	search "shop/docs/tables/search/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheIndexedSearchesFindTheirRecords(t *testing.T) {
	for name, products := range map[string]*admin.Resource[models.Product]{
		"an index":        admin.Products().Table(search.ProductsTable),
		"a stored vector": admin.Products().Table(search.StoredProductsTable),
	} {
		t.Run(name, func(t *testing.T) {
			client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
				panel := admin.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).
					Renderer(react.New()).
					DatabaseNotifications(admin.Notifications).
					Resources(products, admin.Customers().Table(search.EmailsTable), admin.Orders(), admin.OrderItems(), admin.Categories(), admin.Tags())
				o.Migrations = append(o.Migrations, All...)
				o.Packages = []laravel.Package{panel}
			}))
			user := client.Create(factories.User)
			browser := client.ActingAs(&user)

			halogentest.ReadList(t, browser.Get("/admin/products?search=cancelling+battery").AssertOK()).
				AssertCanSeeTableRecords("aria-wireless-headphones").
				AssertCountTableRecords(1)

			customer := client.Create(factories.Customer, func(c *models.Customer) { c.Email = "linh.tran@example.com" })
			halogentest.ReadList(t, browser.Get("/admin/customers?search=NH.TRAN%40").AssertOK()).
				AssertCanSeeTableRecords(customer.ID).
				AssertCountTableRecords(1)
		})
	}
}

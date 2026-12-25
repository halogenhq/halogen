// Package tests holds the examples for docs/production/performance.md.
package tests

import (
	"net/url"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/test-and-deploy/performance/large-tables/admin"
	"shop/policies"
	"shop/tests"
)

//#region test-and-deploy/performance/large-tables-8

// lazyCustomers serves the page's customers in place of Shop's own panel. A
// test of your own panel calls tests.New(t) alone.
func lazyCustomers(_ testing.TB, o *laravel.Options) {
	panel := shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).
		Renderer(react.New()).
		DatabaseNotifications(shop.Notifications).
		Resources(
			shop.Customers().Table(admin.CustomersAfterThePage),
			shop.Orders(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags(),
		)
	o.Packages = []laravel.Package{panel}
}

func TestTheCustomersArriveAfterTheList(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(lazyCustomers))
	admin := client.Create(factories.User)
	customer := client.Create(factories.Customer)

	page := client.ActingAs(&admin).
		Get("/admin/customers?search=" + url.QueryEscape(customer.Email)).
		AssertOK().
		AssertPropMissing("records")

	halogentest.ReadList(t, halogentest.LoadTable(t, page)).
		AssertCanSeeTableRecords(customer.ID)
}

//#endregion test-and-deploy/performance/large-tables-8

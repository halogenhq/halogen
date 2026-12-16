// Package tests holds the test of the Go edition's page "Make records
// findable from global search" (docs/go/resources/global-search.md).
package tests

import (
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/docs/resources/global-search/admin"
	"shop/models"
	"shop/tests"
)

// start returns Shop with a panel of the page's customers and orders, which
// the palette finds.
func start(t *testing.T) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = admin.Panel().Resources(admin.Customers(), admin.Orders())
	}))
}

//#region resources/global-search/13

func TestTheTeamFindsAnOrderByItsCustomer(t *testing.T) {
	client := start(t)
	staff := client.Create(factories.User.State(factories.Staff))
	olivia := client.Create(factories.Customer, func(c *models.Customer) { c.Name = "Olivia Martin" })
	order := client.Create(factories.Order.For(olivia))

	groups := halogentest.AssertGlobalSearch(t, halogentest.GlobalSearch(client.ActingAs(&staff).Client, "/admin", "olivia"))

	halogentest.AssertGlobalSearchResultURL(t, groups, "customers",
		"http://example.com/admin/customers/"+strconv.FormatInt(olivia.ID, 10)+"/edit")
	halogentest.AssertGlobalSearchResultURL(t, groups, "orders",
		"http://example.com/admin/orders/"+order.Number+"/edit")
}

//#endregion resources/global-search/13

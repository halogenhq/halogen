// Package tests holds the test of the page "React to input on the server"
// (docs/forms/conditional-fields.md).
package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	"shop/docs/forms/expressions/live-fields/admin"
	"shop/policies"
	"shop/tests"
)

//#region forms/expressions/live-fields-5

// withLiveCustomer serves the page's orders, whose customer fills the
// shipping country, in place of the shop's own. A test of the app's own panel
// leaves it out of tests.New.
func withLiveCustomer(_ testing.TB, options *laravel.Options) {
	panel := halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(shop.Notifications).
		Resources(admin.Orders(), shop.Customers())
	options.Packages[len(options.Packages)-1] = panel
}

func TestTheCustomerFillsTheCountry(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withLiveCustomer))
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)

	halogentest.ResourceAt("/admin/orders").
		FormState(map[string]any{"number": "10264"}).
		Set("customer_id", customer.ID).
		Send(t, client.ActingAs(&staff).Client).
		AssertSet("shipping_country", customer.Country)
}

//#endregion forms/expressions/live-fields-5

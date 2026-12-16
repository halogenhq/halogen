// Package tests holds the test of the Go edition's page "Wizard"
// (docs/go/layouts/wizard.md).
package tests

//#region layouts/wizard/4
import (
	"testing"

	"go.laravel.com/db"

	"shop/database/factories"
	"shop/tests"
)

func TestTheCustomerStepNeedsACustomer(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))

	client.ActingAs(&staff).
		WithPrecognition().
		WithHeader("Precognition-Validate-Only", "customer_id,shipping_country").
		PostJSON("/admin/orders", map[string]any{"shipping_country": "Iceland"}).
		AssertUnprocessable().
		AssertInvalid("customer_id")
	client.AssertDatabaseMissing("orders", db.Values{"shipping_country": "Iceland"})
}

//#endregion layouts/wizard/4

// Package tests holds the test of the Go edition's page "Form actions"
// (docs/go/forms/form-actions.md).
package tests

//#region forms/form-actions/6
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnOrderShipsToItsCustomer(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer, func(c *models.Customer) { c.Country = "Portugal" })
	orders := halogentest.ResourceAt("/admin/orders")
	browser := client.ActingAs(&staff).Client

	orders.FormAction("use-customer-country", map[string]any{"customer_id": customer.ID}).
		Send(t, browser).
		AssertSet("shipping_country", "Portugal")

	// With no customer chosen, the action answers its 422 and changes nothing.
	orders.FormAction("use-customer-country", map[string]any{}).
		Send(t, browser).
		Response.AssertUnprocessable()
}

//#endregion forms/form-actions/6

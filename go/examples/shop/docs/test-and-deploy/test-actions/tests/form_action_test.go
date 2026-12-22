package tests

//#region testing/actions-and-accounts/form-action
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheButtonFillsTheCustomersCountry(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	mai := client.Create(factories.Customer, func(c *models.Customer) { c.Country = "Vietnam" })

	halogentest.ResourceAt("/admin/orders").
		FormAction("use-customer-country", map[string]any{"customer_id": mai.ID}).
		Send(t, client.ActingAs(&staff).Client).
		AssertSet("shipping_country", "Vietnam")
}

//#endregion testing/actions-and-accounts/form-action

// Package tests holds the test of the Go edition's page "Repeater"
// (docs/go/forms/repeater.md).
package tests

//#region forms/repeater/32
import (
	"strconv"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestOneAddressIsPrimary(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	edit := "/admin/customers/" + strconv.FormatInt(customer.ID, 10) + "/edit"
	browser := client.ActingAs(&staff).Client.From(edit)
	page := browser.Get(edit).AssertOK()
	input := halogentest.ReadFormPage(t, page).Submitted()
	address := func(label string) map[string]any {
		return map[string]any{
			"label": label, "street": "1 Market Street", "city": "San Francisco",
			"country": "United States", "primary": true,
		}
	}
	input["addresses"] = []any{address("Home"), address("Office")}

	halogentest.ResourceAt("/admin/customers").
		SubmittedFrom(t, page).
		Update(t, browser, customer.ID, input).
		AssertInvalid("addresses.1.primary")
}

//#endregion forms/repeater/32

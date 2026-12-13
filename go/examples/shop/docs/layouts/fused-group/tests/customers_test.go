package tests

//#region layouts/fused-group/2
import (
	"strconv"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestAnAddressNeedsItsCity(t *testing.T) {
	client := tests.New(t, withAddresses)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	const list = "/admin/customers"
	edit := list + "/" + strconv.FormatInt(customer.ID, 10) + "/edit"
	browser := client.ActingAs(&staff).Client.From(edit)
	page := browser.Get(edit).AssertOK()
	input := halogentest.ReadFormPage(t, page).Submitted()
	input["addresses"] = []map[string]any{{
		"label": "Home", "street": "1 Market Street", "postal_code": "94105", "city": "", "country": "United States",
	}}

	halogentest.ResourceAt(list).SubmittedFrom(t, page).Update(t, browser, customer.ID, input).
		AssertInvalid("addresses.0.city")
}

//#endregion layouts/fused-group/2

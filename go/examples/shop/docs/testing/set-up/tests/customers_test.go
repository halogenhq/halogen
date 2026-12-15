package tests

//#region testing/set-up/5
import (
	"net/url"
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/tests"
)

func TestStaffKeepTheCustomersThatAdminsDelete(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	customer := client.Create(factories.Customer)
	// The seed's customers come first, so the search finds this one.
	found := "/admin/customers?search=" + url.QueryEscape(customer.Name)

	list := client.ActingAs(&staff).Get(found).AssertOK()
	halogentest.ReadList(t, list).
		AssertCanSeeTableRecords(customer.ID).
		AssertRecordForbidden(schema.RecordAbilityDelete, customer.ID)

	list = client.ActingAs(&admin).Get(found).AssertOK()
	halogentest.ReadList(t, list).AssertRecordAllowed(schema.RecordAbilityDelete, customer.ID)
}

//#endregion testing/set-up/5

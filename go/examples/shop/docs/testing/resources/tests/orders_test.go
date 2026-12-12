// Package tests exercises the examples for Test resource pages and writes.
package tests

//#region testing/resources/1
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestStaffFindAnOrderByNumber(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	other := client.Create(factories.Order)
	browser := client.ActingAs(&staff)

	list := browser.Get("/admin/orders?search=" + order.Number).AssertOK()
	halogentest.AssertTableColumnExists(t, list, "number")
	halogentest.AssertCountTableRecords(t, list, 1)
	halogentest.AssertCanSeeTableRecords(t, list, order.Number)
	halogentest.AssertCanNotSeeTableRecords(t, list, other.Number)

	edit := browser.Get("/admin/orders/"+order.Number+"/edit").AssertOK().
		AssertInertia("Halogen/Resources/Edit").
		AssertProp("record.status", "pending")
	halogentest.ReadFormPage(t, edit).AssertFormFieldExists("number")
}

//#endregion testing/resources/1

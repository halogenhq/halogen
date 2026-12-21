// Package tests holds the examples for docs/test-and-deploy/test-resources.md.
package tests

//#region test-and-deploy/test-resources/1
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
	halogentest.ReadList(t, list).
		AssertTableColumnExists("number").
		AssertCountTableRecords(1).
		AssertCanSeeTableRecords(order.Number).
		AssertCanNotSeeTableRecords(other.Number)

	edit := browser.Get("/admin/orders/"+order.Number+"/edit").AssertOK().
		AssertProp("record.status", "pending")
	halogentest.ReadFormPage(t, edit).AssertFormFieldExists("number")
}

//#endregion test-and-deploy/test-resources/1

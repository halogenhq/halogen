// Package tests holds the examples for docs/test-and-deploy/performance.md.
package tests

//#region test-and-deploy/performance/large-tables-8
import (
	"net/url"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestTheCustomersArriveAfterTheList(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	customer := client.Create(factories.Customer)

	page := client.ActingAs(&admin).
		Get("/admin/customers?search=" + url.QueryEscape(customer.Name)).
		AssertOK()

	halogentest.ReadList(t, halogentest.LoadTable(t, page)).
		AssertCanSeeTableRecords(customer.ID)
}

//#endregion test-and-deploy/performance/large-tables-8

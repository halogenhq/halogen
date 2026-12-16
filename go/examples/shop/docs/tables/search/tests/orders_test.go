// Package tests holds the test of the Go edition's page "Search a table"
// (docs/go/tables/search.md).
package tests

//#region tables/search/14
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffFindAnOrderByItsNumber(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	wanted := client.Create(factories.Order, func(o *models.Order) { o.Number = "40263" })
	other := client.Create(factories.Order, func(o *models.Order) { o.Number = "40481" })

	page := client.ActingAs(&staff).Get("/admin/orders?search=40263").AssertOK()

	halogentest.ReadList(t, page).
		AssertCanSeeTableRecords(wanted.Number).
		AssertCanNotSeeTableRecords(other.Number)
}

//#endregion tables/search/14

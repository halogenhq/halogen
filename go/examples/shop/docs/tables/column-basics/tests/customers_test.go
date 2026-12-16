// Package tests holds the test of the Go edition's page "Column basics"
// (docs/go/tables/column-basics.md).
package tests

//#region tables/column-basics/20
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestTheCustomersListHasACountry(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))

	page := client.ActingAs(&staff).Get("/admin/customers").AssertOK()

	halogentest.ReadList(t, page).AssertTableColumnExists("country")
}

//#endregion tables/column-basics/20

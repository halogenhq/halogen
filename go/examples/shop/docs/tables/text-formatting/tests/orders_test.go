// Package tests checks the orders list of the Go edition's page "TextColumn
// formatting" (docs/go/tables/text-formatting.md).
package tests

//#region tables/text-formatting/25
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestTheListExposesItsDeclaredValues(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)

	page := client.ActingAs(&user).Get("/admin/orders").AssertOK()
	halogentest.ReadList(t, page).AssertTableColumnExists("total")
}

//#endregion tables/text-formatting/25

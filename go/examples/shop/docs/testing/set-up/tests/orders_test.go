// Package tests holds the tests of the Go edition's page "Set up tests"
// (docs/go/testing/set-up.md).
package tests

//#region testing/set-up/1
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestTheTeamOpensTheOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))

	orders := client.ActingAs(&staff).Get("/admin/orders").
		AssertOK().
		AssertProp("resource.slug", "orders")
	halogentest.ReadList(t, orders).AssertTableColumnExists("number")
}

//#endregion testing/set-up/1

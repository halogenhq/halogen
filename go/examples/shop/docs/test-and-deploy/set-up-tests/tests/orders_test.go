// Package tests holds the examples for docs/test-and-deploy/set-up-tests.md.
package tests

//#region test-and-deploy/set-up-tests/1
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

//#endregion test-and-deploy/set-up-tests/1

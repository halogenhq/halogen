// Package tests holds the tests of the Go edition's page "Set up tests"
// (docs/go/testing/set-up.md).
package tests

//#region testing/set-up/1
import (
	"testing"

	"shop/database/factories"
	"shop/tests"
)

func TestTheTeamOpensTheOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))

	client.ActingAs(&staff).Get("/admin/orders").
		AssertOK().
		AssertInertia("Halogen/Resources/Index").
		AssertProp("resource.slug", "orders")
}

//#endregion testing/set-up/1

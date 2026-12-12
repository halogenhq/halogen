// Package tests holds the test of the Go edition's page "Relationship and
// aggregate columns" (docs/go/tables/relationship-columns.md).
package tests

//#region tables/relationship-columns/9
import (
	"testing"

	"shop/database/factories"
	"shop/tests"
)

func TestTheListExposesItsDeclaredValues(t *testing.T) {
	client := tests.New(t)
	user := client.Create(factories.User)
	order := client.Create(factories.Order)

	client.ActingAs(&user).Get("/admin/orders?search="+order.Number).
		AssertProp("records.data.0.items_count", 0)
}

//#endregion tables/relationship-columns/9

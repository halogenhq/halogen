// Package tests holds the test of the Go edition's page "Write an action"
// (docs/go/actions/write-an-action.md).
package tests

//#region actions/write-an-action/5
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestStaffShipAnOpenOrder(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)

	halogentest.CallAction(client.ActingAs(&staff).From("/admin/orders").Client, "/admin/orders/"+order.Number, "mark-as-shipped", nil).
		AssertFlash("toasts.0.title", "Order #"+order.Number+" shipped.").
		AssertFlash("toasts.0.status", "success")
}

//#endregion actions/write-an-action/5

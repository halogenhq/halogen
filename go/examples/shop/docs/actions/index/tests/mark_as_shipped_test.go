// Package tests holds the shipping test for docs/actions/index.md.
package tests

//#region actions/index/write-an-action-5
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

//#endregion actions/index/write-an-action-5

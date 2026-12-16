// Package tests holds the tests of the Go edition's page "Test actions"
// (docs/go/testing/actions.md).
package tests

//#region testing/actions/1
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffShipAPendingOrderOnce(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.Number = "87101" })
	browser := client.ActingAs(&staff).From("/admin/orders").Client

	shipped := halogentest.CallAction(browser, "/admin/orders/87101", "mark-as-shipped", nil)
	halogentest.AssertNotified(t, shipped, schema.StatusSuccess, "Order #87101 shipped.")
	stored := client.Find[models.Order](order.ID)
	if stored.Status != models.OrderStatusShipped || stored.ShippedAt == nil {
		t.Fatalf("the order is %s, shipped at %v", stored.Status, stored.ShippedAt)
	}

	halogentest.CallAction(browser, "/admin/orders/87101", "mark-as-shipped", nil).AssertForbidden()
}

//#endregion testing/actions/1

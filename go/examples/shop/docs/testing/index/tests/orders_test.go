// Package tests exercises the first request in Testing a panel.
package tests

//#region testing/index/2
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestStaffSeeOnlyPendingOrdersInThePendingTab(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order, func(o *models.Order) {
		o.Number, o.Status = "87001", models.OrderStatusPending
	})
	shipped := client.Create(factories.Order, func(o *models.Order) {
		o.Number, o.Status = "87002", models.OrderStatusShipped
	})

	page := client.ActingAs(&staff).Get("/admin/orders?tab=pending&search=8700").AssertOK()
	halogentest.AssertTableColumnExists(t, page, "number")
	halogentest.AssertCountTableRecords(t, page, 1)
	halogentest.AssertCanSeeTableRecords(t, page, pending.Number)
	halogentest.AssertCanNotSeeTableRecords(t, page, shipped.Number)
}

//#endregion testing/index/2

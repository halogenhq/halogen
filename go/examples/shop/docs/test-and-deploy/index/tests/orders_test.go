// Package tests holds the examples for docs/test-and-deploy/index.md.
package tests

//#region test-and-deploy/index/2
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
	halogentest.ReadList(t, page).
		AssertTableColumnExists("number").
		AssertCountTableRecords(1).
		AssertCanSeeTableRecords(pending.Number).
		AssertCanNotSeeTableRecords(shipped.Number)
}

//#endregion test-and-deploy/index/2

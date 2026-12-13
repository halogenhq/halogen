package tests

//#region testing/actions/2
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestOnlyAnOpenOrderOffersToShip(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order, func(o *models.Order) { o.Number = "87001" })
	delivered := client.Create(factories.Order, func(o *models.Order) {
		o.Number, o.Status = "87002", models.OrderStatusDelivered
	})

	page := client.ActingAs(&staff).Get("/admin/orders?search=8700").AssertOK()
	halogentest.AssertRecordActionVisible(t, page, pending.Number, "mark-as-shipped")
	halogentest.AssertRecordActionHidden(t, page, delivered.Number, "mark-as-shipped")
	halogentest.AssertRecordActionHidden(t, page, pending.Number, "delete")
	halogentest.AssertBulkActionVisible(t, page, "mark-selected-as-shipped")
	halogentest.AssertActionHasLabel(t, page, "mark-selected-as-shipped", "Mark as shipped")
}

//#endregion testing/actions/2

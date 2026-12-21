package tests

//#region test-and-deploy/test-actions/2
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
	halogentest.ReadList(t, page).
		AssertRecordActionVisible(pending.Number, "mark-as-shipped").
		AssertRecordActionHidden(delivered.Number, "mark-as-shipped").
		AssertRecordActionHidden(pending.Number, "delete").
		AssertBulkActionVisible("mark-selected-as-shipped")
	halogentest.AssertActionHasLabel(t, page, "mark-selected-as-shipped", "Mark as shipped")
}

//#endregion test-and-deploy/test-actions/2

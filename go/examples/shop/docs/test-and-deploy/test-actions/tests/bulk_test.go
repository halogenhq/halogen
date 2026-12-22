package tests

//#region test-and-deploy/test-actions/3
import (
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestASelectionShipsItsOpenOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order)
	delivered := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusDelivered })
	browser := client.ActingAs(&staff).From("/admin/orders").Client

	keys := []any{pending.Number, delivered.Number}
	list := halogentest.CallBulkAction(browser, "/admin/orders", "mark-selected-as-shipped", keys, nil)
	halogentest.AssertNotification(t, list, halogen.NewNotification("Mark as shipped: done for 1, skipped 1.").
		Body(delivered.Number+" skipped: Only a pending or processing order ships.").
		Status(schema.StatusWarning))
	stored := client.Find[models.Order](pending.ID)
	if stored.Status != models.OrderStatusShipped {
		t.Errorf("the pending order is %s", stored.Status)
	}
	if skipped := client.Find[models.Order](delivered.ID); skipped.Status != models.OrderStatusDelivered {
		t.Errorf("the delivered order is %s", skipped.Status)
	}
}

//#endregion test-and-deploy/test-actions/3

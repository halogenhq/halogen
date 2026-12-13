package tests

//#region testing/actions/3
import (
	"testing"

	"go.laravel.com/model"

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

	keys := []string{pending.Number, delivered.Number}
	list := halogentest.CallBulkAction(browser, "/admin/orders", "mark-selected-as-shipped", keys, nil)
	halogentest.AssertNotified(t, list, schema.StatusWarning, "Mark as shipped: done for 1, skipped 1.")
	halogentest.AssertOutcome(t, list, pending.Number, schema.OutcomeSucceeded)
	halogentest.AssertOutcome(t, list, delivered.Number, schema.OutcomeRejected)
	stored, err := model.Find[models.Order](client.Context(), pending.ID)
	if err != nil {
		t.Fatal(err)
	}
	if stored.Status != models.OrderStatusShipped {
		t.Errorf("the pending order is %s", stored.Status)
	}
}

//#endregion testing/actions/3

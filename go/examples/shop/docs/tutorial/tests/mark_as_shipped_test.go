package tests

//#region tutorial/tests/3
import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
)

func TestShipPending(t *testing.T) {
	client := New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	browser := client.ActingAs(&staff).From("/admin/orders").Client

	response := halogentest.CallAction(browser, "/admin/orders/"+order.Number, "mark-as-shipped", nil)
	halogentest.AssertNotified(t, response, schema.StatusSuccess, "Order #"+order.Number+" shipped.")

	stored, err := model.Find[models.Order](client.Context(), order.ID)
	if err != nil {
		t.Fatal(err)
	}
	if stored.Status != models.OrderStatusShipped || stored.ShippedAt == nil {
		t.Fatalf("expected a shipment, got %s at %v", stored.Status, stored.ShippedAt)
	}
}

func TestShipDelivered(t *testing.T) {
	client := New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusDelivered })
	halogentest.CallAction(client.ActingAs(&staff).Client, "/admin/orders/"+order.Number, "mark-as-shipped", nil).AssertForbidden()
}

func TestShipSelection(t *testing.T) {
	client := New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order)
	delivered := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusDelivered })
	browser := client.ActingAs(&staff).From("/admin/orders").Client

	keys := []string{pending.Number, delivered.Number}
	response := halogentest.CallBulkAction(browser, "/admin/orders", "mark-selected-as-shipped", keys, nil)
	halogentest.AssertNotified(t, response, schema.StatusWarning, "Mark as shipped: done for 1, skipped 1.")

	for id, want := range map[int64]models.OrderStatus{
		pending.ID:   models.OrderStatusShipped,
		delivered.ID: models.OrderStatusDelivered,
	} {
		order, err := model.Find[models.Order](client.Context(), id)
		if err != nil {
			t.Fatal(err)
		}
		if order.Status != want {
			t.Errorf("order %s is %s, want %s", order.Number, order.Status, want)
		}
	}
}

//#endregion tutorial/tests/3

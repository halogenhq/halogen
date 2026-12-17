package tests

//#region testing/assistant/approval
import (
	"net/http"
	"testing"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestAnOrderShipsOnceTheStaffMemberApproves(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withAssistant))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order, func(o *models.Order) { o.Number = "87202" })
	halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("run-action", map[string]any{"resource": "orders", "action": "mark-as-shipped", "keys": []string{"87202"}}),
		halogentest.TextReply("Order #87202 is with the carrier."),
	)
	assistant := halogentest.NewAssistant(t, client, "/admin", &staff)

	asked := assistant.Send("Ship order 87202").
		AssertStatus(schema.MessageStatusAwaitingApproval).
		AssertProposed("run-action", "87202")
	status := func() models.OrderStatus {
		t.Helper()
		found, err := model.Find[models.Order](client.Context(), order.ID)
		if err != nil {
			t.Fatal(err)
		}
		return found.Status
	}
	if got := status(); got != models.OrderStatusPending {
		t.Errorf("the order is %s before the approval", got)
	}

	assistant.Approve(asked).
		AssertStatus(schema.MessageStatusCompleted).
		AssertText("Order #87202 is with the carrier.")
	if got := status(); got != models.OrderStatusShipped {
		t.Errorf("the order is %s after the approval", got)
	}
	assistant.Approve(asked).AssertHTTPStatus(http.StatusConflict)
}

//#endregion testing/assistant/approval

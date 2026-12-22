// Package tests holds the examples for docs/test-and-deploy/test-extensions.md.
package tests

//#region test-and-deploy/test-extensions/assistant-answer
import (
	"testing"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheAssistantAnswersFromTheOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	client.Create(factories.Order, func(o *models.Order) {
		o.Number = "87201"
		o.Notes = new("Leave it with the neighbour at 12.")
	})
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("list-records", map[string]any{"resource": "orders", "search": "87201"}),
		halogentest.TextReply("Order #87201 waits to ship."),
	)

	halogentest.NewAssistant(t, client, "/admin", &staff).
		Send("Which orders wait to ship?").
		AssertStatus(schema.MessageStatusCompleted).
		AssertToolCalled("list-records").
		AssertNothingProposed().
		AssertText("Order #87201 waits to ship.")
	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, "87201")
	})
	provider.AssertNotPrompted("Leave it with the neighbour")
}

//#endregion test-and-deploy/test-extensions/assistant-answer

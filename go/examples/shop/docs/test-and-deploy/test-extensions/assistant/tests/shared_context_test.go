package tests

//#region test-and-deploy/test-extensions/assistant-shared-context
import (
	"testing"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestTheAssistantReadsTheOrderThatThePageShares(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	client.Create(factories.Order, func(o *models.Order) {
		o.Number = "87204"
		o.Notes = new("Gift for Ethan, no invoice in the box.")
	})
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("get-shared-context", map[string]any{}),
		halogentest.TextReply("It goes out today."),
	)

	halogentest.NewAssistant(t, client, "/admin", &staff).
		ShareRecord("orders", "87204").
		Send("When does this one ship?").
		AssertToolCalled("get-shared-context").
		AssertText("It goes out today.")
	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, "87204")
	})
	provider.AssertNotPrompted("no invoice in the box")
}

//#endregion test-and-deploy/test-extensions/assistant-shared-context

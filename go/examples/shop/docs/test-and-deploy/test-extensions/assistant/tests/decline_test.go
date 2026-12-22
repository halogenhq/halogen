package tests

//#region test-and-deploy/test-extensions/assistant-decline
import (
	"testing"

	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestADeclinedDeleteLeavesTheOrder(t *testing.T) {
	client := tests.New(t)
	admin := client.Create(factories.User)
	order := client.Create(factories.Order, func(o *models.Order) { o.Number = "87203" })
	provider := halogentest.FakeAssistant(t, client).Script(
		halogentest.CallReply("delete-record", map[string]any{"resource": "orders", "key": "87203"}),
		halogentest.TextReply("I left order #87203 as it is."),
	)
	conversation := halogentest.NewAssistant(t, client, "/admin", &admin)

	asked := conversation.Send("Delete order 87203")
	conversation.Decline(asked, "The customer paid for it.").
		AssertStatus(schema.MessageStatusCompleted).
		AssertText("I left order #87203 as it is.")
	client.AssertModelExists(&order)
	provider.AssertSent(func(step assistant.StepRequest) bool {
		return halogentest.StepContains(step, "The customer paid for it.")
	})
}

//#endregion test-and-deploy/test-extensions/assistant-decline

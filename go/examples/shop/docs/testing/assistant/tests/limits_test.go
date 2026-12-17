package tests

//#region testing/assistant/limits
import (
	"net/http"
	"testing"

	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"shop/database/factories"
	"shop/tests"
)

func TestTheEleventhMessageInAMinuteWaits(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withAssistant))
	staff := client.Create(factories.User.State(factories.Staff))
	replies := make([]halogentest.Reply, 10)
	for i := range replies {
		replies[i] = halogentest.TextReply("Noted.")
	}
	halogentest.FakeAssistant(t, client).Script(replies...)
	assistant := halogentest.NewAssistant(t, client, "/admin", &staff)
	for range 10 {
		assistant.Send("Note it").AssertStatus(schema.MessageStatusCompleted)
	}

	limited := assistant.RequestTo(http.MethodPost, "", map[string]any{"text": "And this"})
	limited.AssertStatus(http.StatusTooManyRequests)
	if limited.Header.Get("Retry-After") == "" {
		t.Error("the refusal says nothing of when to send again")
	}
}

func TestAProviderOutageFailsTheAnswer(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(withAssistant))
	staff := client.Create(factories.User.State(factories.Staff))
	halogentest.FakeAssistant(t, client).Script(halogentest.FailureReply("The provider is overloaded."))

	halogentest.NewAssistant(t, client, "/admin", &staff).
		Send("Which orders wait to ship?").
		AssertStatus(schema.MessageStatusFailed)
}

//#endregion testing/assistant/limits

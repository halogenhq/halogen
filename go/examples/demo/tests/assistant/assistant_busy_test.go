package assistant_test

import (
	"net/http"
	"strings"
	"testing"

	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// A model past its rate limit or its quota hands the step to the script,
// which says so first, and the next turn asks the model again.
func TestABusyModelHandsItsTurnToTheScript(t *testing.T) {
	client := tests.New(t, laraveltest.Env(map[string]string{
		"AI_PROVIDER":  "ollama",
		"OLLAMA_URL":   "https://model.example/v1",
		"OLLAMA_MODEL": "the-live-model",
	}))
	editor := tests.Hire(t, client.Context(), models.RoleEditor, "lan.pham@theforge.example")
	model := httpclienttest.New(client).Respond("https://model.example/v1/chat/completions",
		httpclienttest.JSON(map[string]any{"error": map[string]any{"message": "Rate limit reached for tokens per minute"}}).
			WithStatus(http.StatusTooManyRequests))
	staff := halogentest.NewAssistant(t, client, forgeAssistant, editor)

	answer := staff.Send("What waits for a review?").
		AssertStatus(schema.MessageStatusCompleted).
		AssertText("Here are the posts in review.")
	if text := answer.Text(); !strings.HasPrefix(text, "The live model is busy, so the demo's script answers this one.") {
		t.Errorf("the answer opens with %q", text)
	}
	asked := len(model.Sent())
	if asked == 0 {
		t.Fatal("the turn never asked the model")
	}

	staff.Send("And the ready ones?")
	if len(model.Sent()) <= asked {
		t.Error("the next turn didn't ask the model again")
	}
}

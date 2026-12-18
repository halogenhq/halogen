package halogen_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
)

func withAssistant(settings *assistant.Assistant) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).FilesDisk("local").
		Conversations(assistant.NewConversations("halogen_conversations")).Assistant(settings)
}

func TestAnAssistantRefusesLimitsThatNoRunFits(t *testing.T) {
	for settings, want := range map[*assistant.Assistant]string{
		assistant.New().MaxSteps(0):         "its assistant takes 0 steps at most, and a run takes from 1 to 50",
		assistant.New().MaxSteps(51):        "its assistant takes 51 steps at most, and a run takes from 1 to 50",
		assistant.New().DailyTokenBudget(0): "its assistant's daily token budget is 0, which no message fits: raise it",
	} {
		if message := boot(t, withAssistant(settings)); !strings.Contains(message, "halogen: the admin panel: "+want) {
			t.Errorf("the boot doesn't say %q:\n%s", want, message)
		}
	}
}

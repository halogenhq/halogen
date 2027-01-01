package halogen_test

import (
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/doctor"
)

func withAssistant(settings *assistant.Assistant) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).FilesDisk("local").
		Conversations(assistant.NewConversations("halogen_conversations")).Assistant(settings)
}

func TestAnAssistantRefusesLimitsThatNoRunFits(t *testing.T) {
	for settings, want := range map[*assistant.Assistant]string{
		assistant.New().MaxSteps(0):         "its assistant takes 0 steps at most, and a run takes from 1 to 50",
		assistant.New().MaxSteps(51):        "its assistant takes 51 steps at most, and a run takes from 1 to 50",
		assistant.New().RateLimit(0):        "its assistant takes 0 messages a minute from a user: let it take 1 or more",
		assistant.New().DailyTokenBudget(0): "its assistant's daily token budget is 0, which no message fits: raise it",
	} {
		if message := boot(t, withAssistant(settings)); !strings.Contains(message, "halogen: the admin panel: "+want) {
			t.Errorf("the boot doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAProviderThatTheEnvironmentCantServeLeavesTheAssistantOffForTheDoctorToName(t *testing.T) {
	panel := withAssistant(assistant.New())
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}, laraveltest.FakeDisk("local"),
		laraveltest.Env(map[string]string{"AI_PROVIDER": "anthropic", "ANTHROPIC_API_KEY": ""}))

	report, err := panel.Checkup(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	if want := "AI_PROVIDER is anthropic, and ANTHROPIC_API_KEY isn't set."; !slices.Contains(report.Findings, doctor.Advice(want)) {
		t.Errorf("the doctor doesn't say %q: %+v", want, report.Findings)
	}
}

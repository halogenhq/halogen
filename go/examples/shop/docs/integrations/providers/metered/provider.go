// Package metered holds a provider of the app's own, for "Choose the assistant's provider".
package metered

//#region integrations/providers/metered-provider
import (
	"context"
	"iter"
	"log/slog"

	"halogenhq.dev/halogen/assistant"
)

// Metered is the provider that it wraps, which logs the tokens of each step as it ends.
type Metered struct {
	Provider assistant.TextProvider
}

// StreamStep streams the wrapped provider's step.
func (m Metered) StreamStep(ctx context.Context, request assistant.StepRequest) iter.Seq2[assistant.StepEvent, error] {
	return func(yield func(assistant.StepEvent, error) bool) {
		for event, err := range m.Provider.StreamStep(ctx, request) {
			if step, ok := event.(assistant.StepResponse); ok {
				slog.InfoContext(ctx, "Assistant step.", "input", step.Usage.InputTokens, "output", step.Usage.OutputTokens)
			}
			if !yield(event, err) {
				return
			}
		}
	}
}

// Assistant answers with Anthropic, through Metered.
func Assistant(anthropicKey string) *assistant.Assistant {
	return assistant.New().Provider(Metered{Provider: assistant.NewAnthropic(anthropicKey)})
}

//#endregion integrations/providers/metered-provider

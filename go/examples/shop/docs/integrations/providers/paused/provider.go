// Package paused holds a provider of the app's own, for "Choose the assistant's provider".
package paused

//#region integrations/providers/provider-of-your-own
import (
	"context"
	"iter"

	"halogenhq.dev/halogen/assistant"
)

// Paused answers every message with a notice while the store renews its contract with its AI provider.
type Paused struct{}

// StreamStep gives the notice as the step's text, and ends the step.
func (Paused) StreamStep(_ context.Context, _ assistant.StepRequest) iter.Seq2[assistant.StepEvent, error] {
	const notice = "The assistant is paused until Monday."
	return func(yield func(assistant.StepEvent, error) bool) {
		if !yield(assistant.TextDelta{Delta: notice}, nil) {
			return
		}
		yield(assistant.StepResponse{Text: notice, FinishReason: assistant.FinishReasonStop}, nil)
	}
}

// Assistant answers with the notice.
func Assistant() *assistant.Assistant {
	return assistant.New().Provider(Paused{})
}

//#endregion integrations/providers/provider-of-your-own

// Package peruser holds an assistant whose provider depends on the user, for "Choose the assistant's provider".
package peruser

//#region integrations/providers/provider-for-each-user
import (
	"context"

	"halogenhq.dev/halogen/assistant"

	"shop/models"
)

// Assistant answers the admins with Anthropic, and the rest of the team with the
// store's own Ollama server, so that their questions stay in the building.
func Assistant(anthropicKey string) *assistant.Assistant {
	return assistant.New().ProviderFunc(func(_ context.Context, user *models.User) (assistant.TextProvider, error) {
		if user.Role != models.RoleAdmin {
			return assistant.NewOpenAICompatible("http://ollama.internal:11434/v1").DefaultModel("llama3.3"), nil
		}
		return assistant.NewAnthropic(anthropicKey), nil
	})
}

//#endregion integrations/providers/provider-for-each-user

// Package peruser holds an assistant whose provider depends on the user, for "Assistant".
package peruser

//#region integrations/assistant/providers-provider-for-each-user
import (
	"context"
	"errors"

	"halogenhq.dev/halogen/assistant"

	"shop/models"
)

// Assistant gives the admins the provider in the environment, and the rest of the
// team the store's own server, so their questions stay in the building.
func Assistant() *assistant.Assistant {
	return assistant.New().ProviderFunc(func(ctx context.Context, user *models.User) (assistant.TextProvider, error) {
		if user.Role == models.RoleAdmin {
			if provider := assistant.EnvironmentProvider(ctx); provider != nil {
				return provider, nil
			}
			return nil, errors.New("set AI_PROVIDER")
		}

		return assistant.NewOpenAICompatible("http://ollama.internal:11434/v1").DefaultModel("llama3.3"), nil
	})
}

//#endregion integrations/assistant/providers-provider-for-each-user

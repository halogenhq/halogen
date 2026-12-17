package assistant

import (
	"context"
	"reflect"

	"halogenhq.dev/halogen/internal/users"
)

// Provider sets the provider that serves every user, in place of the one
// that AI_PROVIDER names:
//
//	assistant.New().Provider(assistant.NewOpenAICompatible("https://api.groq.com/openai/v1").APIKey(key).DefaultModel("openai/gpt-oss-120b"))
func (a *Assistant) Provider(provider TextProvider) *Assistant {
	a.settings.Provider, a.settings.ProviderUser = nil, nil
	if provider != nil {
		a.settings.Provider = func(context.Context) (any, error) { return provider, nil }
	}

	return a
}

// ProviderFunc sets what gives a user's provider, in place of the one that
// AI_PROVIDER names, such as their tenant's own key:
//
//	ProviderFunc(func(ctx context.Context, _ *models.User) (assistant.TextProvider, error) {
//		return assistant.NewAnthropic(publication(ctx).AIKey), nil
//	})
func (a *Assistant) ProviderFunc[U any](provider func(ctx context.Context, user *U) (TextProvider, error)) *Assistant {
	a.settings.Provider, a.settings.ProviderUser = nil, nil
	if provider != nil {
		read := users.ReadOf(provider)
		a.settings.Provider = func(ctx context.Context) (any, error) { return read(ctx) }
		a.settings.ProviderUser = reflect.TypeFor[U]()
	}

	return a
}

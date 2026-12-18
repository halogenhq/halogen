package assistant

import (
	"context"
	"reflect"
	"time"

	"go.laravel.com/rate"

	"halogenhq.dev/halogen/internal/bind"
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

// EnvironmentProvider returns the provider that AI_PROVIDER names, or nil
// where it names none or one that can't serve, for a ProviderFunc that
// answers with it before its own:
//
//	ProviderFunc(func(ctx context.Context, user *models.User) (assistant.TextProvider, error) {
//		if provider := assistant.EnvironmentProvider(ctx); provider != nil {
//			return provider, nil
//		}
//		return script.For(user), nil
//	})
func EnvironmentProvider(ctx context.Context) TextProvider {
	provider, _ := bind.EnvironmentProvider(ctx).(TextProvider)

	return provider
}

// Instructions sets the host's words for the model, which follow Halogen's
// own, such as what a post goes through before it's published.
func (a *Assistant) Instructions(instructions string) *Assistant {
	a.settings.Instructions = instructions

	return a
}

// RateLimit sets how many messages a user sends, 10 a minute unless set. A
// message over it is a 429 that says when to come back.
func (a *Assistant) RateLimit(limit rate.Limit) *Assistant {
	a.settings.RateLimit = limit

	return a
}

// DailyTokenBudget sets how many tokens a user's messages take in a day of
// the panel's time zone, as the provider counts them, a million unless set.
// The run checks it before each step.
func (a *Assistant) DailyTokenBudget(tokens int64) *Assistant {
	a.settings.DailyTokenBudget = &tokens

	return a
}

// WithoutDailyTokenBudget lets a user's messages take any number of tokens.
func (a *Assistant) WithoutDailyTokenBudget() *Assistant {
	a.settings.DailyTokenBudget = nil

	return a
}

// MaxSteps sets how many times one message calls the model, from 1 to 50, 10
// unless set.
func (a *Assistant) MaxSteps(steps int) *Assistant {
	a.settings.MaxSteps = steps

	return a
}

// Retention sets how long a conversation stays after its last message, 90
// days unless set, after which halogen:prune deletes it.
func (a *Assistant) Retention(retention time.Duration) *Assistant {
	a.settings.Retention = retention

	return a
}

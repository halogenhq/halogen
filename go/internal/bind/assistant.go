package bind

import (
	"context"
	"reflect"
	"time"

	"go.laravel.com/rate"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/users"
)

// Assistant is the settings of a panel's assistant.
type Assistant struct {
	// VisibleFor allows the users who open it, everyone when nil, and User is
	// the type of the users whom its ability takes.
	VisibleFor *users.Named
	User       reflect.Type
	// Description is the line under an empty conversation's heading.
	Description *i18n.Label
	// Suggestions are the questions that an empty conversation offers, or
	// SuggestionsFunc gives them for the request's user, whose type is
	// SuggestionsUser.
	Suggestions     []i18n.Label
	SuggestionsFunc func(ctx context.Context) []i18n.Label
	SuggestionsUser reflect.Type
	// KeyBindings are the shortcuts that open it.
	KeyBindings []string
	// Provider gives the provider of a request's user, an
	// assistant.TextProvider, which the panel's own types can't name here.
	// None leaves it to the environment, and ProviderUser is the type of the
	// users whom it takes.
	Provider     func(ctx context.Context) (any, error)
	ProviderUser reflect.Type
	// Instructions are the host's words for the model, after Halogen's own.
	Instructions string
	// RateLimit is how many messages a user sends, and DailyTokenBudget how
	// many tokens of a user's a day may take, none for no limit.
	RateLimit        rate.Limit
	DailyTokenBudget *int64
	// MaxSteps is how many times one message calls the model.
	MaxSteps int
	// Retention is how long a conversation stays after its last message.
	Retention time.Duration
	// ShareScreens allows the users who share a saved screen with the
	// panel's others, nobody when nil, and ShareScreensUser is the type of
	// the users whom its ability takes.
	ShareScreens     *users.Named
	ShareScreensUser reflect.Type
	// Widgets are the host's widgets that a screen may show, each with the
	// filters that it reads.
	Widgets []WidgetItem
	// Actions are the actions of the panel and of its pages that the
	// assistant may propose.
	Actions []ActionRef
}

type environmentProviderKey struct{}

// WithEnvironmentProvider returns ctx in which a ProviderFunc reads provider,
// the one that AI_PROVIDER names, or nil.
func WithEnvironmentProvider(ctx context.Context, provider any) context.Context {
	return context.WithValue(ctx, environmentProviderKey{}, provider)
}

// EnvironmentProvider returns what WithEnvironmentProvider put on ctx.
func EnvironmentProvider(ctx context.Context) any {
	return ctx.Value(environmentProviderKey{})
}

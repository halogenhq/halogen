package auth

import (
	"context"
	"slices"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// MultiFactorAuthenticationProvider is a second factor of the host's or a
// plugin's own, such as codes by text message, which the challenge after
// the password asks for once the user turns it on, beside the built-in app
// and email codes. Before an answer is checked, the attempt counts against
// the challenge's limit of five a minute per user, whatever the provider. A
// provider keeps what an answer is checked against on the server, scoped to
// the user, and for what it sends to one browser to the session too
// ([Challenge]); an answer passes once.
type MultiFactorAuthenticationProvider[U auth.Authenticatable] interface {
	// ID returns the provider's ID among the panel's providers, in kebab
	// case, which the challenge's answer names, such as sms.
	ID() string
	// Label returns what the choice between providers calls this one, in
	// the locale of ctx.
	Label(ctx context.Context) string
	// IsEnabled reports whether user has turned the factor on, so that the
	// challenge asks for it.
	IsEnabled(user *U) bool
	// Input returns what the user answers the challenge with, such as a
	// code of six digits.
	Input() schema.MultiFactorChallengeInput
	// Prepare gets the challenge ready as it opens on this provider, such
	// as sending a code.
	Prepare(ctx context.Context, challenge Challenge[U]) error
	// Verify reports whether answer passes the challenge, which spends it.
	Verify(ctx context.Context, challenge Challenge[U], answer string) (bool, error)
	// Disable turns the factor off for user, with everything that it
	// stored.
	Disable(ctx context.Context, user *U) error
}

// MultiFactorAuthenticationProviderActions is a provider that manages
// itself on the user's profile and on the set-up page with actions of the
// user menu's kind, such as
// action.NewUserMenuAction(SetUpSms{}): its set-up, which verifies a code
// before it saves the factor, and turning it off. An action's Authorize
// decides whether the user sees it, and each runs at POST
// {panel}/multi-factor-authentication/{id}/actions/{action}.
type MultiFactorAuthenticationProviderActions interface {
	Actions() []MenuAction
}

// MenuAction is an action of the user menu's kind, which runs for the
// logged-in user on no record.
type MenuAction interface {
	BindMenuAction(target bind.ActionTarget) (*bind.Action, error)
}

// Challenge is the challenge of a user whose password passed, with what
// scopes its state to their attempt.
type Challenge[U any] struct {
	// User is the user whose password passed.
	User *U
	// Panel is the panel's path, such as /admin, so that a panel's state
	// never passes another's challenge.
	Panel string
	// Session is the session's ID, so that what one browser received, such
	// as a code it was sent, never passes another browser's challenge.
	Session string
}

// Provider adds provider after the providers set before it, in the order
// the challenge offers them.
func (m *MultiFactorAuthentication[U]) Provider(provider MultiFactorAuthenticationProvider[U]) *MultiFactorAuthentication[U] {
	m.order = append(m.order, provider.ID())
	m.providers = append(m.providers, provider)

	return m
}

// Providers returns the host's and the plugins' own providers, in the
// panel's order.
func (m *MultiFactorAuthentication[U]) Providers() []MultiFactorAuthenticationProvider[U] {
	return slices.Clone(m.providers)
}

// ProviderOf returns the host's or a plugin's provider whose ID is id.
func (m *MultiFactorAuthentication[U]) ProviderOf(id string) (MultiFactorAuthenticationProvider[U], bool) {
	at := slices.IndexFunc(m.providers, func(provider MultiFactorAuthenticationProvider[U]) bool { return provider.ID() == id })
	if at < 0 {
		return nil, false
	}

	return m.providers[at], true
}

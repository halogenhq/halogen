package accounts

import (
	"context"
	"fmt"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/mail"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// MultiFactorAuthentication offers app and email codes, and the host's and
// the plugins' own providers, to a panel's users, which
// halogen.Panel.MultiFactorAuthentication turns on.
type MultiFactorAuthentication[U auth.Authenticatable] struct {
	app       *AppAuthentication
	email     *EmailAuthentication
	providers []MultiFactorAuthenticationProvider[U]
	order     []string
	required  func(*U) bool
}

// NewMultiFactorAuthentication returns a second step for users who enable a
// provider.
func NewMultiFactorAuthentication[U auth.Authenticatable]() *MultiFactorAuthentication[U] {
	return &MultiFactorAuthentication[U]{}
}

// App offers codes from an authenticator app.
func (m *MultiFactorAuthentication[U]) App(app *AppAuthentication) *MultiFactorAuthentication[U] {
	m.order = append(m.order, "app")
	m.app = app

	return m
}

// Email offers codes sent to the user's MailAddress.
func (m *MultiFactorAuthentication[U]) Email(email *EmailAuthentication) *MultiFactorAuthentication[U] {
	m.order = append(m.order, "email")
	m.email = email

	return m
}

// Required requires a second factor of every member.
func (m *MultiFactorAuthentication[U]) Required() *MultiFactorAuthentication[U] {
	return m.RequiredFor(func(*U) bool { return true })
}

// RequiredFor requires a second factor of the users whom required names.
func (m *MultiFactorAuthentication[U]) RequiredFor(required func(user *U) bool) *MultiFactorAuthentication[U] {
	m.required = required

	return m
}

// Provider adds provider after the providers set before it, in the order
// the challenge offers them.
func (m *MultiFactorAuthentication[U]) Provider(provider MultiFactorAuthenticationProvider[U]) *MultiFactorAuthentication[U] {
	m.order = append(m.order, provider.ID())
	m.providers = append(m.providers, provider)

	return m
}

// BindMultiFactorAuthentication hands the panel the settings, which it
// checks against the user's model when it boots.
func (m *MultiFactorAuthentication[U]) BindMultiFactorAuthentication() accountsession.Factors {
	factors := accountsession.Factors{Order: slices.Clone(m.order)}
	for _, provider := range m.providers {
		factors.Providers = append(factors.Providers, boundProvider[U]{provider})
	}
	if m.required != nil {
		factors.Required = func(user auth.Authenticatable) bool { return m.required(users.As[U](user)) }
	}
	if m.app != nil {
		factors.App = new(m.app.settings)
	}
	if m.email != nil {
		factors.Email = new(m.email.settings)
	}

	return factors
}

// AppAuthentication accepts six-digit codes from an authenticator app.
type AppAuthentication struct {
	settings accountsession.App
}

// NewAppAuthentication returns app authentication without recovery codes.
func NewAppAuthentication() *AppAuthentication {
	return &AppAuthentication{settings: accountsession.App{RecoveryCodeCount: 8}}
}

// BrandName names the issuer in the authenticator in place of the panel's
// brand.
func (a *AppAuthentication) BrandName(name string) *AppAuthentication {
	a.settings.Brand = name

	return a
}

// Recoverable gives the user single-use recovery codes on setup, eight
// unless RecoveryCodeCount sets another count.
func (a *AppAuthentication) Recoverable() *AppAuthentication {
	a.settings.Recoverable = true

	return a
}

// RecoveryCodeCount sets how many recovery codes to issue at once.
func (a *AppAuthentication) RecoveryCodeCount(count int) *AppAuthentication {
	a.settings.RecoveryCodeCount = count

	return a
}

// WithoutRecoveryCodeRegeneration keeps a user from replacing their
// recovery codes.
func (a *AppAuthentication) WithoutRecoveryCodeRegeneration() *AppAuthentication {
	a.settings.WithoutRecoveryCodeRegeneration = true

	return a
}

// EmailAuthentication offers a six-digit code by email.
type EmailAuthentication struct {
	settings accountsession.Email
}

// NewEmailAuthentication gives a code four minutes to pass.
func NewEmailAuthentication() *EmailAuthentication {
	return &EmailAuthentication{settings: accountsession.Email{CodeExpiry: 4 * time.Minute}}
}

// CodeExpiry sets how long a mailed code lasts, such as 10 * time.Minute.
// The panel fails to boot when it is shorter than a second.
func (e *EmailAuthentication) CodeExpiry(expiry time.Duration) *EmailAuthentication {
	e.settings.CodeExpiry = expiry

	return e
}

// EmailAuthenticationCode is the queued mail that carries a sign-in code.
type EmailAuthenticationCode struct {
	Code             string
	ExpiresInMinutes int
}

// Build returns the sign-in mail.
func (e EmailAuthenticationCode) Build() mail.Message {
	return mail.Message{
		Subject: "Your sign-in code",
		Text:    fmt.Sprintf("Enter %s to finish signing in. The code expires in %d minutes. If you didn't try to sign in, change your password.", e.Code, e.ExpiresInMinutes),
	}
}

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
// user menu's kind, such as action.NewUserMenuAction(SetUpSms{}): its
// set-up, which verifies a code before it saves the factor, and turning it
// off. An action's Authorize decides whether the user sees it, and each
// runs at POST {panel}/multi-factor-authentication/{id}/actions/{action}.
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

type boundProvider[U auth.Authenticatable] struct {
	MultiFactorAuthenticationProvider[U]
}

func (p boundProvider[U]) IsEnabled(user auth.Authenticatable) bool {
	return p.MultiFactorAuthenticationProvider.IsEnabled(users.As[U](user))
}

func (p boundProvider[U]) Prepare(ctx context.Context, challenge accountsession.Challenge) error {
	return p.MultiFactorAuthenticationProvider.Prepare(ctx, challengeOf[U](challenge))
}

func (p boundProvider[U]) Verify(ctx context.Context, challenge accountsession.Challenge, answer string) (bool, error) {
	return p.MultiFactorAuthenticationProvider.Verify(ctx, challengeOf[U](challenge), answer)
}

func (p boundProvider[U]) Disable(ctx context.Context, user auth.Authenticatable) error {
	return p.MultiFactorAuthenticationProvider.Disable(ctx, users.As[U](user))
}

func (p boundProvider[U]) Actions() []accountsession.MenuAction {
	managed, ok := p.MultiFactorAuthenticationProvider.(MultiFactorAuthenticationProviderActions)
	if !ok {
		return nil
	}
	var actions []accountsession.MenuAction
	for _, action := range managed.Actions() {
		actions = append(actions, action)
	}

	return actions
}

func challengeOf[U any](challenge accountsession.Challenge) Challenge[U] {
	return Challenge[U]{User: users.As[U](challenge.User), Panel: challenge.Panel, Session: challenge.Session}
}

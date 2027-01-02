package accounts

import (
	"context"
	"encoding/json/jsontext"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/mail"

	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/signature"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// MultiFactorAuthentication offers app and email codes, passkeys, and the
// host's and the plugins' own providers, to a panel's users, which
// halogen.Panel.MultiFactorAuthentication turns on.
type MultiFactorAuthentication struct {
	factorsBinding

	app       *AppAuthentication
	email     *EmailAuthentication
	passkeys  *PasskeyAuthentication
	providers []accountsession.Provider
	order     []string
	required  *users.Named
	users     users.Taken
}

// NewMultiFactorAuthentication returns a second step for users who enable a
// provider.
func NewMultiFactorAuthentication() *MultiFactorAuthentication {
	m := &MultiFactorAuthentication{}
	m.factorsBinding = m.bindMultiFactorAuthentication

	return m
}

// Their own names keep the bindings' and the binder's types out of the
// documentation.
type (
	factorsBinding    = accountsession.FactorsBinding
	panelActionBinder = bind.PanelActionBinder
)

// App offers codes from an authenticator app.
func (m *MultiFactorAuthentication) App(app *AppAuthentication) *MultiFactorAuthentication {
	m.order = append(m.order, "app")
	m.app = app

	return m
}

// Email offers codes sent to the user's MailAddress.
func (m *MultiFactorAuthentication) Email(email *EmailAuthentication) *MultiFactorAuthentication {
	m.order = append(m.order, "email")
	m.email = email

	return m
}

// Passkeys offers the passkeys that the user registers on their profile.
func (m *MultiFactorAuthentication) Passkeys(passkeys *PasskeyAuthentication) *MultiFactorAuthentication {
	m.order = append(m.order, "passkey")
	m.passkeys = passkeys

	return m
}

// Required requires a second factor of every member.
func (m *MultiFactorAuthentication) Required() *MultiFactorAuthentication {
	m.required = users.NamedCheck("", func(context.Context) error { return nil })

	return m
}

// RequiredFor requires a second factor of the users whom ability allows, a
// policy's function without a record, as
// RequiredFor(policies.RequiresSecondFactor). The function alone decides it,
// even when package ability declares its name: the panel's AuthorizeFunc
// hooks don't answer it and Abilities doesn't list it, since a hook that
// denies what a role lacks would lift the requirement.
func (m *MultiFactorAuthentication) RequiredFor[U any, A ~func() auth.Ability[U]](ability A) *MultiFactorAuthentication {
	m.users.Add[U]()
	m.required = users.RestrictionOf(ability)

	return m
}

// Provider adds provider after the providers set before it, in the order
// the challenge offers them.
func (m *MultiFactorAuthentication) Provider[U auth.Authenticatable](provider MultiFactorAuthenticationProvider[U]) *MultiFactorAuthentication {
	m.users.Add[U]()
	m.order = append(m.order, provider.ID())
	m.providers = append(m.providers, boundProvider[U]{provider})

	return m
}

func (m *MultiFactorAuthentication) bindMultiFactorAuthentication() accountsession.Factors {
	factors := accountsession.Factors{
		Passkeys: m.passkeys != nil, Providers: slices.Clone(m.providers), Order: slices.Clone(m.order), Required: m.required, Users: m.users,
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

// PasskeyAuthentication lets a user answer the challenge with one of their
// passkeys: their device's fingerprint reader, face or security key. The
// host of APP_URL is the passkeys' relying party, so a passkey works at
// that address alone, over HTTPS or on localhost.
type PasskeyAuthentication struct{}

// NewPasskeyAuthentication returns passkey authentication, whose passkeys
// the user's row keeps in a passkeys column of type *db.JSON[[]Passkey].
func NewPasskeyAuthentication() *PasskeyAuthentication {
	return &PasskeyAuthentication{}
}

// Passkey is a passkey that a user registered, as their row stores it:
//
//	Passkeys *db.JSON[[]accounts.Passkey] `json:"-"`
type Passkey struct {
	// ID is the credential's ID, in hexadecimal, which the profile names it
	// by to remove it.
	ID string `json:"id"`
	// Name is what the user called it, such as Work laptop.
	Name string `json:"name"`
	// CreatedAt is when the user registered it.
	CreatedAt time.Time `json:"created_at"`
	// LastUsedAt is when it last passed a challenge, or nil.
	LastUsedAt *time.Time `json:"last_used_at"`
	// Credential is the WebAuthn credential, with its public key and its
	// signature counter, which the panel alone reads and writes.
	Credential jsontext.Value `json:"credential"`
}

// EmailAuthenticationCode is the queued mail that carries a sign-in code, in
// the reader's language.
type EmailAuthenticationCode struct {
	Code             string
	ExpiresInMinutes int
}

// Build returns the sign-in mail.
func (e EmailAuthenticationCode) Build(ctx context.Context) mail.Message {
	return mail.Message{
		Subject: messages.Message(ctx, "mail.sign_in_code.subject"),
		Text: paragraphs(
			mailText(ctx, "mail.sign_in_code.intro", ""),
			e.Code,
			mailExpiry(ctx, "mail.sign_in_code.expiry", e.ExpiresInMinutes)+" "+messages.Message(ctx, "mail.sign_in_code.unexpected"),
		),
	}
}

// MultiFactorAuthenticationProvider is a second factor of the host's or a
// plugin's own, such as codes by text message, which the challenge after
// the password asks for once the user turns it on, beside the built-in app
// and email codes and passkeys. Before an answer is checked, the attempt
// counts against the challenge's limit of five a minute per user, whatever
// the provider. A provider keeps what an answer is checked against on the
// server, scoped to the user, and for what it sends to one browser to the
// session too ([Challenge]); an answer passes once.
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
	// Input returns what the user answers the challenge with: a code of a
	// number of digits, or the assertion of a passkey, as the browser
	// returns it, in JSON.
	Input() schema.MultiFactorChallengeInput
	// Prepare gets the challenge ready, such as sending a code, and returns
	// what it did. A provider of codes prepares as the challenge first opens
	// on it, and again as the user asks for a new code, so a reload sends
	// none. A provider of passkeys prepares on each visit. A
	// *rate.TooManyAttemptsError sends no code and leaves the last one
	// standing.
	Prepare(ctx context.Context, challenge Challenge[U]) (Prepared, error)
	// Verify reports whether answer passes the challenge, which spends it.
	Verify(ctx context.Context, challenge Challenge[U], answer string) (bool, error)
	// Disable turns the factor off for user, with everything that it
	// stored.
	Disable(ctx context.Context, user *U) error
}

// MultiFactorAuthenticationProviderActions is a provider that manages
// itself on the user's profile and on the set-up page with actions of the
// panel, such as action.NewPanelAction(SetUpSms{}): its set-up, which
// verifies a code before it saves the factor, and turning it off. An action's
// Authorize decides whether the user sees it. Each runs at
// POST {panel}/multi-factor-authentication/{id}/actions/{action}, and
// requires a recent password confirmation, as every change of a factor does.
type MultiFactorAuthenticationProviderActions interface {
	Actions() []PanelAction
}

// PanelAction is an action of the panel, which runs for the logged-in user
// on no record.
type PanelAction interface {
	panelActionBinder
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

// Prepared is what getting a challenge ready did. Its zero value is a
// provider that had nothing to do, such as one of an authenticator app's
// codes.
type Prepared struct {
	// CodeSent is whether a code went out to the user, for whom the
	// challenge then offers to send a new one.
	CodeSent bool
	// PasskeyOptions is the options of a passkey's ceremony, which the
	// browser passes to navigator.credentials.get, for a provider whose
	// input is a passkey.
	PasskeyOptions jsontext.Value
}

type boundProvider[U auth.Authenticatable] struct {
	MultiFactorAuthenticationProvider[U]
}

func (p boundProvider[U]) IsEnabled(user auth.Authenticatable) bool {
	return p.MultiFactorAuthenticationProvider.IsEnabled(users.As[U](user))
}

func (p boundProvider[U]) Prepare(ctx context.Context, challenge accountsession.Challenge) (accountsession.Prepared, error) {
	prepared, err := p.MultiFactorAuthenticationProvider.Prepare(ctx, challengeOf[U](challenge))

	return accountsession.Prepared(prepared), err
}

func (p boundProvider[U]) Verify(ctx context.Context, challenge accountsession.Challenge, answer string) (bool, error) {
	return p.MultiFactorAuthenticationProvider.Verify(ctx, challengeOf[U](challenge), answer)
}

func (p boundProvider[U]) Problem() string {
	return signature.MismatchOfShared[MultiFactorAuthenticationProviderActions](p.MultiFactorAuthenticationProvider, "Actions() []accounts.PanelAction")
}

func (p boundProvider[U]) Actions() []accountsession.PanelAction {
	managed, ok := p.MultiFactorAuthenticationProvider.(MultiFactorAuthenticationProviderActions)
	if !ok {
		return nil
	}
	var actions []accountsession.PanelAction
	for _, action := range managed.Actions() {
		actions = append(actions, action)
	}

	return actions
}

func challengeOf[U any](challenge accountsession.Challenge) Challenge[U] {
	return Challenge[U]{User: users.As[U](challenge.User), Panel: challenge.Panel, Session: challenge.Session}
}

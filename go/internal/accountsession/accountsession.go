// Package accountsession holds what the public accounts package and the
// panel's account flows share without a cycle between them: what the flows
// keep in the session, which halogentest seeds to start a test past them,
// the account scope of a panel request, and the settings that the accounts
// builders hand the panel.
package accountsession

import (
	"context"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json/jsontext"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/auth/social"
	"go.laravel.com/crypt"
	"go.laravel.com/session"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// ConfirmedKey is the session key of the user's last password
// confirmation.
const ConfirmedKey = "halogen.password_confirmed"

// LoggedInKey is the session key of the user's last login with their own
// credentials, which neither a remember cookie nor an impersonation is. It
// holds a Confirmed too.
const LoggedInKey = "halogen.logged_in"

// Confirmed is when the user whose ID is User last confirmed their
// password, or a second factor in its place. Type is their type, since a
// panel of another may share the session and have a user with the ID. One
// that 0.5.0 kept has none.
type Confirmed struct {
	User, Type string
	At         time.Time
}

// Confirm returns user's confirmation at now.
func Confirm(user auth.Authenticatable, now time.Time) Confirmed {
	return Confirmed{User: user.AuthIdentifier(), Type: userType(user), At: now}
}

// IsOf reports whether user gave the confirmation.
func (c Confirmed) IsOf(ctx context.Context, user auth.Authenticatable) bool {
	if c.Type == "" {
		return c.User == user.AuthIdentifier() && isOnlyType(ctx, user)
	}

	return c.User == user.AuthIdentifier() && c.Type == userType(user)
}

// KeyOf returns the session key at which the users of user's type keep what
// key names, beside those of a panel of another type.
func KeyOf(key string, user auth.Authenticatable) string {
	_, whole := registry.TypeNames(kindOf(user))

	return key + ":" + whole
}

// PutConfirmed keeps user's confirmation at now at key. Halogen 0.5.0 reads
// the one at key itself, during a deploy.
func PutConfirmed(session *session.Session, key string, user auth.Authenticatable, now time.Time) {
	confirmed := Confirm(user, now)
	session.Put(KeyOf(key, user), confirmed)
	session.Put(key, confirmed)
}

// ConfirmedOf returns the last confirmation at key of a user of user's type.
func ConfirmedOf(session *session.Session, key string, user auth.Authenticatable) (Confirmed, bool) {
	if confirmed, ok := session.Value[Confirmed](KeyOf(key, user)); ok {
		return confirmed, true
	}

	return session.Value[Confirmed](key)
}

// PutMark keeps user's Mark at key, which the users of another type have of
// their own.
func PutMark(ctx context.Context, session *session.Session, key string, user auth.Authenticatable) {
	if !isOnlyType(ctx, user) {
		key = KeyOf(key, user)
	}
	session.Put(key, Mark(ctx, user))
}

// HasMark reports whether the session has user's Mark at key.
func HasMark(ctx context.Context, session *session.Session, key string, user auth.Authenticatable) bool {
	mark := Mark(ctx, user)

	return session.Get(KeyOf(key, user)) == mark || session.Get(key) == mark
}

// Mark returns what the session keeps of user who passed a check: their ID,
// with their type where the application's panels have users of several.
func Mark(ctx context.Context, user auth.Authenticatable) string {
	if isOnlyType(ctx, user) {
		return user.AuthIdentifier()
	}

	return userType(user) + ":" + user.AuthIdentifier()
}

func isOnlyType(ctx context.Context, user auth.Authenticatable) bool {
	return registry.From(ctx).UserType(kindOf(user)) == ""
}

// The whole name, which no panel that is added later changes.
func userType(user auth.Authenticatable) string {
	return registry.TypeIdentity(kindOf(user))
}

func kindOf(user auth.Authenticatable) reflect.Type {
	kind := reflect.TypeOf(user)
	if kind.Kind() == reflect.Pointer {
		kind = kind.Elem()
	}

	return kind
}

// ImpersonatorKey is the session key of an impersonation.
const ImpersonatorKey = "halogen.impersonator"

// Impersonation is the user whose ID is Actor acting as the one whose ID is
// Target, from the panel at the path Panel.
type Impersonation struct {
	Panel, Actor, Target string
	// Fingerprint signs the actor's password hash.
	Fingerprint string
	// Passed is whether the actor had passed their own second factor.
	Passed bool
}

// Fingerprint signs user's password hash with the application's key.
func Fingerprint(ctx context.Context, user auth.Authenticatable) (string, error) {
	keys, err := crypt.From(ctx)
	if err != nil {
		return "", err
	}

	return sign(keys.Keys()[0], user), nil
}

// IsStillBy reports whether the actor's password is the one that they
// started the impersonation with.
func (i Impersonation) IsStillBy(ctx context.Context, actor auth.Authenticatable) (bool, error) {
	keys, err := crypt.From(ctx)
	if err != nil {
		return false, err
	}

	return slices.ContainsFunc(keys.Keys(), func(key []byte) bool {
		return hmac.Equal([]byte(sign(key, actor)), []byte(i.Fingerprint))
	}), nil
}

type impersonatorKey struct{}

// WithImpersonator returns ctx with actor as the user whom an impersonation's
// checks read, for a test whose users are in no database.
func WithImpersonator(ctx context.Context, actor auth.Authenticatable) context.Context {
	return context.WithValue(ctx, impersonatorKey{}, actor)
}

// ImpersonatorOf returns the user that WithImpersonator put on ctx, or nil.
func ImpersonatorOf(ctx context.Context) auth.Authenticatable {
	actor, _ := ctx.Value(impersonatorKey{}).(auth.Authenticatable)

	return actor
}

func sign(key []byte, user auth.Authenticatable) string {
	signed := hmac.New(sha256.New, key)
	signed.Write([]byte("halogen.impersonation:" + user.AuthPassword()))

	return hex.EncodeToString(signed.Sum(nil))
}

// VerificationPromptKey is the session key of the panel page that a
// sign-up's verified email returns to.
const VerificationPromptKey = "halogen.verification.prompt"

// Scope is the account state of a panel request, which the panel's account
// middleware puts on the request's context.
type Scope struct {
	// Request is the panel request.
	Request *web.Request
	// Guest is whether the request is a guest's read of a resource.
	Guest bool
	// Recent is whether the user confirmed it's them within the panel's
	// window, or logged in within it where the login stands for that.
	Recent bool
	// Given is whether the request's form gave the user's current password.
	Given bool
	// Blank is the error of the current password that the request's form
	// shows and the user left blank.
	Blank error
	// Confirm refuses a save that asks for the password of a user whose
	// password the panel doesn't take, until they confirm otherwise. It is
	// nil for the others.
	Confirm func(context.Context) error
	// Destination is where a password confirmation returns to, which
	// Require sets when it refuses the request.
	Destination string
	// Path is the panel's path, such as /admin.
	Path string
	// Require refuses r until the user confirms their password, for the
	// action named action, or for the page without one.
	Require func(r *web.Request, action string) error
	// Change sends the links of user's change to email, or is nil when the
	// panel verifies no email change.
	Change func(r *web.Request, user any, email string) error
	// Switch reports whether the signed-in user may act as target.
	Switch func(ctx context.Context, target any) error
}

type scopeKey struct{}

// With returns ctx with scope.
func With(ctx context.Context, scope *Scope) context.Context {
	var confirm func(context.Context) error
	if scope != nil {
		confirm = scope.Confirm
	}

	return context.WithValue(bind.WithoutPassword(ctx, confirm), scopeKey{}, scope)
}

// From returns the scope on ctx, or nil outside a panel request.
func From(ctx context.Context) *Scope {
	scope, _ := ctx.Value(scopeKey{}).(*Scope)

	return scope
}

// App is an authenticator app's settings.
type App struct {
	Brand                           string
	Recoverable                     bool
	WithoutRecoveryCodeRegeneration bool
	RecoveryCodeCount               int
}

// Email is the settings of codes by email.
type Email struct {
	CodeExpiry time.Duration
}

// Factors is a panel's multi-factor authentication as its builder sets it,
// over the host's and the plugins' own providers.
type Factors struct {
	App      *App
	Email    *Email
	Passkeys bool
	// Providers is the host's and the plugins' own providers.
	Providers []Provider
	// Order is the providers' IDs in the order the challenge offers them,
	// app, email and passkey among them.
	Order []string
	// Required is the ability that requires a second factor of a user who
	// has it, nil for nobody.
	Required *users.Named
	// Users is what the providers and Required take.
	Users users.Taken
}

// Provider is the host's or a plugin's accounts.MultiFactorAuthenticationProvider
// over the users that the panel holds.
type Provider interface {
	ID() string
	Label(ctx context.Context) string
	IsEnabled(user auth.Authenticatable) bool
	Input() schema.MultiFactorChallengeInput
	Prepare(ctx context.Context, challenge Challenge) (Prepared, error)
	Verify(ctx context.Context, challenge Challenge, answer string) (bool, error)
	// Actions binds the actions with which the provider manages itself, none
	// for a provider without any.
	Actions() []PanelAction
}

// PanelAction is an action of the panel, which runs for the logged-in user.
type PanelAction interface {
	BindPanelAction(target bind.ActionTarget) (*bind.Action, error)
}

// Challenge is the accounts.Challenge of a user that the panel holds.
type Challenge struct {
	User           auth.Authenticatable
	Panel, Session string
}

// Prepared is accounts.Prepared.
type Prepared struct {
	CodeSent       bool
	PasskeyOptions jsontext.Value
}

// Registration is a sign-up page as its builder binds it: the host's form
// and its problem, and the function that validates the input and creates
// the user.
type Registration struct {
	Form     bind.Form
	Err      error
	Register func(r *web.Request, password string, passwordErr error) (auth.Authenticatable, error)
}

// Page is a login or a password reset page as its builder sets it, over the
// panel's fields F.
type Page[F any] struct {
	// Data is the type of what the form collects besides the panel's fields.
	Data reflect.Type
	// Form lays out the form over data, a pointer to a Data, and the panel's
	// fields, or is nil for the panel's own.
	Form func(probe *bind.Probe, data any, fields F) (bind.Form, error)
	// Authenticate checks the request with data, or is nil for no check.
	Authenticate func(r *web.Request, data any) error
}

// SocialProvider is a social login's button and the scopes it asks for.
type SocialProvider struct {
	Name   social.Provider
	Label  i18n.Label
	Icon   schema.Icon
	Scopes []string
}

// PageBinding is the page that an accounts.Page holds.
type PageBinding struct{ page any }

// PageOf returns the binding of page.
func PageOf[F any](page *Page[F]) PageBinding { return PageBinding{page} }

// BindPage returns the page's settings, over the panel's fields F.
func (b PageBinding) BindPage[F any]() *Page[F] { return b.page.(*Page[F]) }

// RegistrationBinding is the sign-up page that an accounts.Registration
// holds.
type RegistrationBinding struct{ registration *Registration }

// RegistrationOf returns the binding of registration.
func RegistrationOf(registration *Registration) RegistrationBinding {
	return RegistrationBinding{registration}
}

// BindRegistration returns the bound form and the function that creates
// the user.
func (b RegistrationBinding) BindRegistration() *Registration { return b.registration }

// SocialProviderBinding is an accounts.Provider's settings.
type SocialProviderBinding func() SocialProvider

// BindProvider returns the button's settings.
func (b SocialProviderBinding) BindProvider() SocialProvider { return b() }

// FactorsBinding is an accounts.MultiFactorAuthentication's settings.
type FactorsBinding func() Factors

// BindMultiFactorAuthentication returns the settings, which the panel
// checks against the user's model when it boots.
func (b FactorsBinding) BindMultiFactorAuthentication() Factors { return b() }

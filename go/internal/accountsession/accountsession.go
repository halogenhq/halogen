// Package accountsession holds what the public accounts package and the
// panel's account flows share without a cycle between them: what the flows
// keep in the session, which halogentest seeds to start a test past them,
// the account scope of a panel request, and the settings that the accounts
// builders hand the panel.
package accountsession

import (
	"context"
	"time"

	"go.laravel.com/auth/social"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// ConfirmedKey is the session key of the user's last password
// confirmation.
const ConfirmedKey = "halogen.password_confirmed"

// Confirmed is when the user whose ID is User last confirmed their
// password, or a second factor in its place.
type Confirmed struct {
	User string
	At   time.Time
}

// ImpersonatorKey is the session key of an impersonation.
const ImpersonatorKey = "halogen.impersonator"

// Impersonation is the user whose ID is Actor acting as the one whose ID is
// Target, from the panel at the path Panel.
type Impersonation struct{ Panel, Actor, Target string }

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
	// Recent is whether the user confirmed their password within the
	// panel's window.
	Recent bool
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
	return context.WithValue(ctx, scopeKey{}, scope)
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
// over the host's and the plugins' own providers of type P.
type Factors[U, P any] struct {
	App   *App
	Email *Email
	// Providers is the host's and the plugins' own providers.
	Providers []P
	// Order is the providers' IDs in the order the challenge offers them,
	// app and email among them.
	Order    []string
	Required func(user *U) bool
}

// Registration is a sign-up page as its builder binds it: the host's form
// and its problem, and the function that validates the input and creates
// the user.
type Registration[U any] struct {
	Form     bind.Form
	Err      error
	Register func(r *web.Request, password string, passwordErr error) (*U, error)
}

// SocialProvider is a social login's button and the scopes it asks for.
type SocialProvider struct {
	Name   social.Provider
	Label  i18n.Label
	Icon   schema.Icon
	Scopes []string
}

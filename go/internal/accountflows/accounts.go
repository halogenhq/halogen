// Package accountflows runs a panel's account flows: guests' reads,
// password confirmation, verified email changes, impersonation, social
// login, sign-up and the second factors, which package halogen configures
// from its setters over the builders of package accounts.
package accountflows

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"log/slog"
	"strings"
	"time"
	"unicode"

	"go.laravel.com/auth"
	"go.laravel.com/auth/social"
	"go.laravel.com/config"
	"go.laravel.com/event"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/web"
	"golang.org/x/text/unicode/norm"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/panelsession"
	"halogenhq.dev/halogen/internal/signature"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// Accounts is a panel's account flows: the settings that the panel's
// setters write, and what Mount hands them of the panel.
type Accounts struct {
	Registration            *accountsession.Registration
	ConfirmationTimeout     time.Duration
	GuestAccess             bool
	Impersonation           bool
	EmailChangeVerification bool
	// WithoutPasswordLogin takes no password, at the login or to confirm.
	WithoutPasswordLogin bool
	// SocialProviders is the social login's providers, nil without a
	// social login.
	SocialProviders []*accounts.Provider
	// FindForSocialLogin finds the user of a provider's profile.
	FindForSocialLogin func(ctx context.Context, profile *social.Profile) (auth.Authenticatable, error)

	users    users.Users
	services Services
	reads    map[string]bool

	socialClients map[social.Provider]*config.OAuthClient
}

// New returns the flows of a panel of users, whose password confirmations
// last three hours.
func New(users users.Users) *Accounts {
	return &Accounts{users: users, ConfirmationTimeout: 3 * time.Hour}
}

// Services is what the flows take of the panel: its paths and session key,
// its access ability, its second factors and login limit, its messages,
// and the steps of its login that the flows share.
type Services struct {
	Path, Login, LoginField, Intended string
	Access                            users.Check
	// Impersonates reports whether the panel at path has Impersonation and
	// lets in the user on ctx, whichever panel serves the request.
	Impersonates func(ctx context.Context, path string) (bool, error)
	// Factors is the panel's second factors, nil without any.
	Factors    *MultiFactor
	LoginLimit rate.Limit
	Trans      func(ctx context.Context, key string, replace map[string]string) string
	Throttled  func(ctx context.Context, retry time.Duration) string
	// NotifyThrottled sends the toast that names the seconds left.
	NotifyThrottled func(ctx context.Context, tooMany *rate.TooManyAttemptsError)
	Notify          func(ctx context.Context, toast schema.Notification)
	PasswordField   func(ctx context.Context, name, key string) *schema.TextInput
	AfterPassword   func(r *web.Request, user auth.Authenticatable, remember bool) *web.Response
	LoginFailed     func(r *web.Request, login string, user auth.Authenticatable)
	LockedOut       func(r *web.Request, login string, retryAfter time.Duration)
	Verification    bool
	Verify          func(r *web.Request)
	// ReaderLocale returns the language that a mail to user is written in.
	ReaderLocale func(ctx context.Context, user auth.Authenticatable) string
}

// The URL path of path under the panel, whose own ends in a slash at the root of a host.
func (s Services) url(path string) string {
	return strings.TrimSuffix(s.Path, "/") + path
}

// Mount registers the account routes on the panel's stack: guest's for
// sign-up and social login, signedIn's for stopping an impersonation,
// challenged's for the confirm page, which a user passes to set up the
// second factor that the panel requires, and member's for the rest.
func (a *Accounts) Mount(route, guest, signedIn, challenged, member *routing.Router, services Services) {
	a.services = services
	if a.Registration != nil {
		guest.Get("/register", a.showRegistration).Name("register")
		guest.Post("/register", a.register)
	}
	for _, provider := range a.SocialProviders {
		settings := provider.BindProvider()
		name := string(settings.Name)
		guest.Get("/auth/"+name+"/redirect", func(r *web.Request) *web.Response { return a.socialRedirect(r, settings) }).Name("social." + name + ".redirect")
		guest.Get("/auth/"+name+"/callback", func(r *web.Request) *web.Response { return a.socialCallback(r, settings) }).Name("social." + name + ".callback")
	}
	if a.EmailChangeVerification {
		member.Get("/email-change/verify", a.verifyChange).Name("email-change.verify")
		route.Get("/email-change/revert", a.revertChange).Name("email-change.revert")
	}
	if a.Impersonation {
		// A file of messages that the panel lacks is a 404 to a guest too, not the login page.
		member.Get("/{impersonation}/{user}", a.start).Name("impersonation.start").
			Where("impersonation", func(segment string) bool { return segment != "lang" })
		signedIn.Delete("/impersonation", a.stop).Name("impersonation.stop")
	}
	challenged.Get("/confirm-password", a.showConfirmation).Name("confirm-password")
	challenged.Without(panelsession.Write{}).Get("/confirm-password/status", a.confirmationStatus).Name("confirm-password.status")
	challenged.Post("/confirm-password", a.confirm)
	challenged.Post("/confirm-password/codes", a.resend).Name("confirm-password.codes")
}

// Problems returns what keeps the flows from working in a panel, with
// tenants or not, whose users log in with login.
func (a *Accounts) Problems(tenants bool, login string) []error {
	problems := a.socialProblems()
	if a.GuestAccess && tenants {
		problems = append(problems, errors.New("halogen: a guest belongs to no tenant: drop GuestAccess from the panel with tenants"))
	}
	if a.ConfirmationTimeout < time.Second {
		problems = append(problems, fmt.Errorf("halogen: PasswordConfirmation(%s) is over before the action that asks for it runs: give it at least a second", a.ConfirmationTimeout))
	}
	if a.EmailChangeVerification {
		if _, ok := a.users.New().(accounts.HasEmailChangeVerification); !ok {
			problems = append(problems, errors.New("halogen: EmailChangeVerification needs a user implementing accounts.HasEmailChangeVerification"))
		}
	}
	if a.Impersonation {
		if _, ok := a.users.New().(accounts.HasImpersonation); !ok {
			problems = append(problems, errors.New("halogen: Impersonation needs a user implementing accounts.HasImpersonation"))
		}
		if problem := signature.Mismatch[impersonable](a.users.New(), "CanBeImpersonated() bool"); problem != "" {
			problems = append(problems, fmt.Errorf("halogen: the panel's users, %s, have %s", a.users.Type(), problem))
		}
	}
	if a.Registration != nil {
		if err := checkRegistration(a.Registration, login); err != nil {
			problems = append(problems, fmt.Errorf("halogen: registration: %w", err))
		}
	}

	return problems
}

func (a *Accounts) notify(ctx context.Context, title string, status schema.Status, persistent bool) {
	toast := schema.Notification{Title: title, Status: status}
	if persistent {
		toast.Duration = &schema.NotificationDurationPersistent
	}
	a.services.Notify(ctx, toast)
}

func (a *Accounts) rateError(r *web.Request, field string, err error) *web.Response {
	if limit, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
		return web.Invalid(field, a.services.Throttled(r, limit.RetryAfter))
	}

	return web.Fail(err)
}

// LogIn logs in a user who proved who they are with a password, a social
// account or a sign-up, and returns nil. One with Laravel's own second factor
// gets the answer that leads to the application's challenge page instead,
// which leads back to the panel.
func (a *Accounts) LogIn(r *web.Request, user auth.Authenticatable, remember bool) *web.Response {
	err := a.users.LoginWithTwoFactor(r, user, remember)
	if err == nil {
		return nil
	}
	page, missing := urls.Route(r, "two-factor.challenge")
	if !errors.Is(err, auth.ErrTwoFactorRequired) || missing != nil {
		return web.Fail(err)
	}
	intended, _ := r.Session().Pull[string](a.services.Intended)
	// The key that auth.RedirectIntended reads on the application's page.
	r.Session().Put("url.intended", cmp.Or(intended, urls.To(r, a.services.Path)))
	if r.ExpectsJSON() {
		return web.Fail(err)
	}

	// The page is none of the panel's, so the browser leaves the panel for it.
	return inertia.Location(page)
}

type bucket struct {
	key   string
	limit rate.Limit
}

func limitLink(r *web.Request, scope, panel, id string) error {
	for _, key := range []string{scope + ".ip:" + panel + "|" + r.IPNetwork(), scope + ":" + panel + "|" + id} {
		if _, err := rate.Attempt(r, key, rate.PerMinute(6)); err != nil {
			return err
		}
	}

	return nil
}

func dispatch(r *web.Request, e any) {
	logEvent(r, e)
	dispatchUnlogged(r, e)
}

func logEvent(ctx context.Context, e any) {
	member := func(level slog.Level, message, panel, actor, ip string) {
		slog.Log(ctx, level, message, "panel", panel, "actor", actor, "ip", ip)
	}
	switch e := e.(type) {
	case accounts.Registered:
		member(slog.LevelInfo, "Panel registration", e.Panel, e.Actor, e.IP)
	case accounts.EmailChangeRequested:
		member(slog.LevelInfo, "Panel email change requested", e.Panel, e.Actor, e.IP)
	case accounts.EmailChanged:
		member(slog.LevelInfo, "Panel email changed", e.Panel, e.Actor, e.IP)
	case accounts.EmailChangeReverted:
		member(slog.LevelWarn, "Panel email change reverted", e.Panel, e.Actor, e.IP)
	case accounts.PasswordConfirmed:
		member(slog.LevelInfo, "Panel password confirmed", e.Panel, e.Actor, e.IP)
	case accounts.PasswordConfirmationFailed:
		member(slog.LevelWarn, "Panel password confirmation failed", e.Panel, e.Actor, e.IP)
	case accounts.ImpersonationStarted:
		slog.WarnContext(ctx, "Panel impersonation started", "panel", e.Panel, "actor", e.Actor, "impersonated", e.Impersonated, "ip", e.IP)
	case accounts.ImpersonationStopped:
		slog.InfoContext(ctx, "Panel impersonation stopped", "panel", e.Panel, "actor", e.Actor, "impersonated", e.Impersonated, "ip", e.IP)
	}
}

// An event of Laravel's may hold the user, whose password hash the log never sees.
func dispatchUnlogged(r *web.Request, e any) {
	if err := event.Dispatch(r, e); err != nil {
		r.Report(err)
	}
}

// LoginKey is what a throttle counts a login by, as Laravel's does, so that
// the other spellings of a login that a database matches share its limit:
// another case, accents, fullwidth letters and characters that don't show. A
// letter that Laravel has no ASCII for stays as it is, so that the logins of
// other scripts keep limits of their own.
func LoginKey(login string) string {
	var key strings.Builder
	for _, letter := range norm.NFKD.String(login) {
		if unicode.In(letter, unicode.M, unicode.C) {
			continue
		}
		key.WriteString(cmp.Or(str.ASCII(string(letter)), string(letter)))
	}

	return strings.ToLower(strings.TrimSpace(key.String()))
}

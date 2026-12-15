package halogen

import (
	"cmp"
	"context"
	"fmt"
	"log/slog"
	"slices"
	"strings"
	"time"

	"go.laravel.com/auth/social"

	"halogenhq.dev/halogen/accounts"
)

// defaultTimebox is the timebox unless the panel's Timebox sets one: above
// the slowest path that a guest without the password takes, one bcrypt
// check at the default cost with the user's queries, and far above the
// reset link's cache and queue writes.
const defaultTimebox = 500 * time.Millisecond

// accountOptions are how the panel's account pages answer: the host's own
// pages in place of the panel's, their paths, their timebox, their password
// inputs and the email verification gate.
type accountOptions struct {
	login                      AnyAccountPage
	requestPasswordReset       AnyAccountPage
	resetPassword              AnyAccountPage
	loginSlug                  string
	requestPasswordResetSlug   string
	resetPasswordSlug          string
	registrationSlug           string
	timebox                    time.Duration
	withoutRevealablePasswords bool
	emailVerification          bool
	withoutLogin               bool
}

// LoginRouteSlug sets the login page's path segment, login unless set, as
// LoginRouteSlug("sign-in") serves it at {panel}/sign-in.
func (p *Panel[U]) LoginRouteSlug(slug string) *Panel[U] {
	p.checks.sets("LoginRouteSlug")
	p.account.loginSlug = p.accountSlug(slug)

	return p
}

// RequestPasswordResetRouteSlug sets the path segment of the page that asks
// for a reset link, forgot-password unless set.
func (p *Panel[U]) RequestPasswordResetRouteSlug(slug string) *Panel[U] {
	p.checks.sets("RequestPasswordResetRouteSlug")
	p.account.requestPasswordResetSlug = p.accountSlug(slug)

	return p
}

// ResetPasswordRouteSlug sets the path segment of the page that sets a new
// password, reset-password unless set: the link opens {panel}/{slug}/{token}.
func (p *Panel[U]) ResetPasswordRouteSlug(slug string) *Panel[U] {
	p.checks.sets("ResetPasswordRouteSlug")
	p.account.resetPasswordSlug = p.accountSlug(slug)

	return p
}

// RegistrationRouteSlug sets the path segment of the sign-up page that
// Registration offers, register unless set.
func (p *Panel[U]) RegistrationRouteSlug(slug string) *Panel[U] {
	p.checks.sets("RegistrationRouteSlug")
	p.account.registrationSlug = p.accountSlug(slug)

	return p
}

// Timebox sets how long the login and a request for a reset link take at
// least, from the request's start, so that an existing account and an
// unknown login answer after the same time, as Laravel's Timebox does:
// 500ms unless set, as Timebox(800 * time.Millisecond).
//
// Set it above the slowest path on the panel's hardware, a password check
// at the application's bcrypt cost with the user's queries. A request that
// takes longer answers at once and logs a warning with its budget and the
// time it took. A throttled attempt answers at once, since the throttle
// counts by address and login whether or not the account exists.
func (p *Panel[U]) Timebox(budget time.Duration) *Panel[U] {
	p.checks.sets("Timebox")
	if budget < time.Millisecond {
		p.checks.problem(fmt.Errorf("the timebox %s isn't positive: give Timebox a millisecond or more", budget))
	}
	p.account.timebox = budget

	return p
}

// WithoutRevealablePasswords leaves out the button that shows a typed
// password, which the password inputs of the panel's own forms have: the
// login, the new password of a reset and the profile's password update.
func (p *Panel[U]) WithoutRevealablePasswords() *Panel[U] {
	p.account.withoutRevealablePasswords = true

	return p
}

// WithoutLogin sends guests to the application's own login page, the route
// named login, in place of the panel's, which the panel then leaves out. An
// Inertia visit loads the panel's page in full, which the application then
// takes there, and the application's login returns the guest with
// auth.RedirectIntended, as it returns any guest that auth.Authenticate
// stopped.
func (p *Panel[U]) WithoutLogin() *Panel[U] {
	p.account.withoutLogin = true

	return p
}

// Registration offers sign-up on the login page, at {panel}/register unless
// RegistrationRouteSlug sets another path, with page's form and the two
// password fields that the panel adds.
func (p *Panel[U]) Registration(page *accounts.Registration[U]) *Panel[U] {
	p.checks.sets("Registration")
	p.accounts.Registration = page

	return p
}

// SocialLogin offers a login with each of providers on the login page, for
// the users whom U's FindForSocialLogin finds by the provider's profile:
//
//	panel.SocialLogin(accounts.NewProvider(social.GitHub))
//
// The panel then checks their access and second factor as after a
// password. A user type without FindForSocialLogin doesn't compile.
func (p *Panel[U]) SocialLogin[PU interface {
	*U
	accounts.HasSocialLogin[U]
}](providers ...*accounts.Provider) *Panel[U] {
	p.checks.sets("SocialLogin")
	p.accounts.SocialProviders = append([]*accounts.Provider{}, providers...)
	p.accounts.FindForSocialLogin = func(ctx context.Context, profile *social.Profile) (*U, error) {
		return PU(new(U)).FindForSocialLogin(ctx, profile)
	}

	return p
}

// GuestAccess opens the resources' lists and View pages to guests, under
// each resource's guest policies.
func (p *Panel[U]) GuestAccess() *Panel[U] {
	p.accounts.GuestAccess = true

	return p
}

// Impersonation lets the users whose CanImpersonate allows it act as
// another user, through accounts.NewImpersonateAction's signed link, until
// the banner's stop action returns them.
func (p *Panel[U]) Impersonation() *Panel[U] {
	p.accounts.Impersonation = true

	return p
}

// EmailChangeVerification keeps a user's address until they follow the
// link that accounts.RequestEmailChange sends the new one, and sends the
// old one a link that undoes the change.
func (p *Panel[U]) EmailChangeVerification() *Panel[U] {
	p.accounts.EmailChangeVerification = true

	return p
}

// PasswordConfirmation sets how long a user's password confirmation lasts,
// three hours unless set, for the pages and actions that require one.
func (p *Panel[U]) PasswordConfirmation(timeout time.Duration) *Panel[U] {
	p.checks.sets("PasswordConfirmation")
	p.accounts.ConfirmationTimeout = timeout

	return p
}

// loginPath returns where a guest logs in: the panel's login page, or else
// the panel's own path, which takes them to the application's.
func (p *Panel[U]) loginPath() string {
	if p.account.withoutLogin {
		return p.path
	}

	return strings.TrimSuffix(p.path, "/") + "/" + p.loginSlug()
}

// loginURL returns the URL of loginPath.
func (p *Panel[U]) loginURL(ctx context.Context) string {
	return p.ownURL(ctx, p.loginPath())
}

// loginProblems returns the settings that need the panel's own login page
// beside WithoutLogin.
func (p *Panel[U]) loginProblems() []error {
	if !p.account.withoutLogin {
		return nil
	}
	var problems []error
	if p.account.login != nil {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has a Login page and WithoutLogin, which leaves it no login page to show: drop one of them", p.id))
	}
	if p.accounts.HasSocialProviders() {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has a social login and no login page, where its buttons show: drop WithoutLogin", p.id))
	}

	return problems
}

// accountSlug returns slug, noting a problem when it isn't one path segment
// of letters, digits, - and _.
func (p *Panel[U]) accountSlug(slug string) string {
	segment := slug != "" && strings.Trim(slug, "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_") == ""
	if !segment {
		p.checks.problem(fmt.Errorf("the login page's slug %q isn't one path segment of letters, digits, - and _", slug))
	}

	return slug
}

// loginSlug returns the login page's path segment.
func (p *Panel[U]) loginSlug() string {
	if p.account.loginSlug == "" {
		return "login"
	}

	return p.account.loginSlug
}

// requestPasswordResetSlug returns the path segment of the page that asks
// for a reset link.
func (p *Panel[U]) requestPasswordResetSlug() string {
	if p.account.requestPasswordResetSlug == "" {
		return "forgot-password"
	}

	return p.account.requestPasswordResetSlug
}

// resetPasswordSlug returns the path segment of the page that sets a new
// password.
func (p *Panel[U]) resetPasswordSlug() string {
	if p.account.resetPasswordSlug == "" {
		return "reset-password"
	}

	return p.account.resetPasswordSlug
}

// accountSlugs returns the path segments of the panel's account pages,
// which no resource or page may take.
func (p *Panel[U]) accountSlugs() []string {
	return []string{p.loginSlug(), p.requestPasswordResetSlug(), p.resetPasswordSlug(), p.registrationSlug()}
}

// registrationSlug returns the path segment of the sign-up page.
func (p *Panel[U]) registrationSlug() string {
	return cmp.Or(p.account.registrationSlug, "register")
}

// accountProblems returns what keeps the account pages from working.
func (p *Panel[U]) accountProblems() []error {
	return slices.Concat(p.passwordResetProblems(), p.emailVerificationProblems(), p.accountPageProblems(), p.loginProblems())
}

// revealable returns whether the password inputs of the panel's own forms
// show what the user typed on request.
func (p *Panel[U]) revealable() *bool {
	if p.account.withoutRevealablePasswords {
		return nil
	}

	return new(true)
}

// waitOut waits until the panel's timebox has passed since started, or ctx
// ends. A request that took longer answers at once, with a warning that
// names the budget to raise.
func (p *Panel[U]) waitOut(ctx context.Context, started time.Time) {
	budget := p.account.timebox
	if budget == 0 {
		budget = defaultTimebox
	}
	elapsed := time.Since(started)
	if elapsed >= budget {
		slog.WarnContext(ctx, "Panel request overran its timebox", "budget_ms", budget.Milliseconds(), "elapsed_ms", elapsed.Milliseconds())
		return
	}
	timer := time.NewTimer(budget - elapsed)
	defer timer.Stop()
	select {
	case <-timer.C:
	case <-ctx.Done():
	}
}

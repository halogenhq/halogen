package halogen

import (
	"context"
	"fmt"
	"log/slog"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/auth/social"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// Above the slowest path without the password, one bcrypt check at the default cost with the user's queries.
const defaultTimebox = 500 * time.Millisecond

type accountOptions struct {
	// guard is the host's own, nil for Laravel's session guard.
	guard                      web.Middleware
	login                      *accountsession.Page[accounts.LoginFields]
	requestPasswordReset       *accountsession.Page[accounts.RequestPasswordResetFields]
	resetPassword              *accountsession.Page[accounts.ResetPasswordFields]
	pages                      accountPages
	timebox                    time.Duration
	withoutRevealablePasswords bool
	emailVerification          bool
	withoutLogin               bool
	passkeyLogin               bool
	passkeyEndpoints           bool
	idleTimeout                time.Duration
	loginLifetime              time.Duration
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
// counts by network and login whether or not the account exists.
func (p *Panel[U]) Timebox(budget time.Duration) *Panel[U] {
	p.engine.checks.sets("Timebox")
	if budget < time.Millisecond {
		p.engine.checks.problem(fmt.Errorf("the timebox %s isn't positive: give Timebox a millisecond or more", budget))
	}
	p.engine.account.timebox = budget

	return p
}

// WithoutRevealablePasswords leaves out the button that shows a typed
// password, which the password inputs of the panel's own forms have: the
// login, the new password of a reset and the profile's password update.
func (p *Panel[U]) WithoutRevealablePasswords() *Panel[U] {
	p.engine.account.withoutRevealablePasswords = true

	return p
}

// WithoutLogin sends guests to the application's own login page, the route
// named login, in place of the panel's, which the panel then leaves out. An
// Inertia visit loads the panel's page in full, which the application then
// takes there, and the application's login returns the guest with
// auth.RedirectIntended, as it returns any guest that auth.Authenticate
// stopped. That login calls accounts.RecordLogin once it logged a user in.
func (p *Panel[U]) WithoutLogin() *Panel[U] {
	p.engine.account.withoutLogin = true

	return p
}

// WithoutPasswordLogin takes no password: the login page shows the buttons
// of SocialLogin and PasskeyLogin alone, and the profile has no form that
// changes the password. A user confirms it's them with their second factor,
// or else by logging in again.
//
// Only the host sets it. The panel fails to boot beside PasswordReset,
// Registration, Login and WithoutLogin, and without a social or a passkey
// login. A panel shares its session with the application, so one that
// another login page of the same users lets in is let in here.
func (p *Panel[U]) WithoutPasswordLogin() *Panel[U] {
	p.engine.checks.hostOnly("WithoutPasswordLogin")
	p.engine.accounts.WithoutPasswordLogin = true

	return p
}

// Registration offers sign-up on the login page, at {panel}/register, with
// page's form and the two password fields that the panel adds.
func (p *Panel[U]) Registration(page *accounts.Registration[U]) *Panel[U] {
	p.engine.checks.sets("Registration")
	p.engine.accounts.Registration = nil
	if page != nil {
		p.engine.accounts.Registration = page.BindRegistration()
	}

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
	p.engine.checks.sets("SocialLogin")
	p.engine.accounts.SocialProviders = append([]*accounts.Provider{}, providers...)
	p.engine.accounts.FindForSocialLogin = func(ctx context.Context, profile *social.Profile) (auth.Authenticatable, error) {
		user, err := PU(new(U)).FindForSocialLogin(ctx, profile)

		return users.Held(user), err
	}

	return p
}

// GuestAccess opens the resources' lists and View pages to guests, under
// each resource's guest policies. Only the host sets it: the panel fails to
// boot when a plugin does.
func (p *Panel[U]) GuestAccess() *Panel[U] {
	p.engine.checks.hostOnly("GuestAccess")
	p.engine.accounts.GuestAccess = true

	return p
}

// Impersonation lets the users whose CanImpersonate allows it act as
// another user, through accounts.NewImpersonateAction's signed link, until
// the banner's stop action returns them.
func (p *Panel[U]) Impersonation() *Panel[U] {
	p.engine.accounts.Impersonation = true

	return p
}

// EmailChangeVerification keeps a user's address until they follow the
// link that accounts.RequestEmailChange sends the new one, and sends the
// old one a link that undoes the change.
func (p *Panel[U]) EmailChangeVerification() *Panel[U] {
	p.engine.accounts.EmailChangeVerification = true

	return p
}

// PasswordConfirmation sets how long a user's password confirmation lasts,
// three hours unless set and at least a second, for every change of their second factors and for
// the pages and actions that require one. A user with a second factor
// confirms with it, and one whose AuthPassword is empty and who has no
// second factor by logging in.
func (p *Panel[U]) PasswordConfirmation(timeout time.Duration) *Panel[U] {
	p.engine.checks.sets("PasswordConfirmation")
	p.engine.accounts.ConfirmationTimeout = timeout

	return p
}

func (p *panel) loginPath() string {
	if p.account.withoutLogin {
		return p.path
	}

	return p.basePath() + "/login"
}

func (p *panel) loginURL(ctx context.Context) string {
	return p.ownURL(ctx, p.loginPath())
}

func (p *panel) loginProblems() []error {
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

func (p *panel) passwordlessProblems() []error {
	if !p.accounts.WithoutPasswordLogin {
		return nil
	}
	var problems []error
	for _, conflict := range []struct {
		has  bool
		says string
	}{
		{p.account.withoutLogin, "has no login page of its own: drop WithoutPasswordLogin or WithoutLogin"},
		{p.account.login != nil, "never shows the form of its Login page: drop Login"},
		{p.passwordReset, "resets a password that it never asks for: drop PasswordReset"},
		{p.accounts.Registration != nil, "asks for a password at the sign-up: drop Registration"},
		{!p.accounts.HasSocialProviders() && !p.account.passkeyLogin, "has no way to log in: add SocialLogin or PasskeyLogin"},
	} {
		if conflict.has {
			problems = append(problems, fmt.Errorf("halogen: the %s panel has WithoutPasswordLogin and %s", p.id, conflict.says))
		}
	}

	return problems
}

func (p *panel) accountProblems() []error {
	logins := p.guardProblems
	if p.account.guard == nil {
		logins = func() []error {
			return slices.Concat(p.loginProblems(), p.passkeyLoginProblems(), p.passwordlessProblems())
		}
	}

	return slices.Concat(p.passwordResetProblems(), p.emailVerificationProblems(), p.accountPageProblems(), logins())
}

// The sign-up page's password fields, beside the host's own.
func (p *panel) newPasswordSchema(ctx context.Context, name, key string) *schema.TextInput {
	password := &schema.TextInput{
		FieldBase:    schema.FieldBase{Name: name, Label: p.trans(ctx, key, nil), Required: true},
		Autocomplete: schema.AutocompleteNewPassword,
		Type:         schema.TextInputTypePassword,
	}
	if !p.account.withoutRevealablePasswords {
		password.Revealable = new(true)
	}

	return password
}

func (p *panel) waitOut(ctx context.Context, started time.Time) {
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

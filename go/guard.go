package halogen

import (
	"errors"
	"fmt"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/maintenance"
	"halogenhq.dev/halogen/internal/panelsession"
)

// Guard logs the panel's users in with user, the application's own request
// guard as auth.Via takes it, in place of Laravel's session guard, such as
// for a token in a cookie of its own:
//
//	halogen.NewPanel("staff", policies.ViewPanel).Guard(guards.Staff).WithoutLogin()
//
// The panel runs user on each of its requests, once the session has
// started, and asks its access ability about the one it returns. A nil user
// or an error that matches auth.ErrUserNotFound or sql.ErrNoRows is a guest,
// who goes to the application's route named login, as WithoutLogin says.
// "Log out" ends the session and leads there too. A credential outside the
// session still logs the user in until the application ends it.
//
// The Profile has no form that changes the password and no devices. The
// panel fails to boot with its own login page, PasswordReset, Registration,
// SocialLogin, PasskeyLogin, Impersonation, IdleTimeout, LoginLifetime and
// WithoutPasswordLogin, which need the session guard. Only the host sets it.
func (p *Panel[U]) Guard(user func(r *web.Request) (*U, error)) *Panel[U] {
	p.engine.checks.hostOnly("Guard")
	if user == nil {
		p.engine.checks.problem(errors.New("Guard got nil: give it a function that returns the request's user, or leave Guard out for the session's"))

		return p
	}
	p.engine.account.guard = auth.Via(user).Optional()

	return p
}

func (p *panel) runGuard(r *web.Request, next web.Next) *web.Response {
	r = r.WithContext(accountflows.WithoutImpersonation(r.Context()))
	// A migration of the users' table would fail the guard of a request that the panel holds.
	if _, held := maintenance.Held(r); held {
		return next(r)
	}

	return panelsession.Guard{Guard: p.account.guard}.Handle(r, func(r *web.Request) *web.Response {
		p.accounts.Enter(r, p.id)

		return next(r)
	})
}

// Laravel's session guard alone changes a password and ends the other sessions that it opened.
func (p *panel) changesPassword() bool {
	return p.account.guard == nil && !p.accounts.WithoutPasswordLogin
}

// endLogin ends the login of this browser, whose guard keeps its own in the session or elsewhere.
func (p *panel) endLogin(r *web.Request, logout func(r *web.Request) error) error {
	if p.account.guard == nil {
		return logout(r)
	}

	r.Session().Invalidate()

	return nil
}

func (p *panel) guardProblems() []error {
	var problems []error
	if !p.account.withoutLogin {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has Guard and a login page, which logs users in to Laravel's session guard: add WithoutLogin, which sends guests to the application's own", p.id))
	}
	for _, other := range []struct {
		has    bool
		setter string
	}{
		{p.passwordReset, "PasswordReset"},
		{p.accounts.Registration != nil, "Registration"},
		{p.accounts.HasSocialProviders(), "SocialLogin"},
		{p.account.passkeyLogin, "PasskeyLogin"},
		{p.accounts.WithoutPasswordLogin, "WithoutPasswordLogin"},
		{p.accounts.Impersonation, "Impersonation"},
		{p.account.idleTimeout > 0, "IdleTimeout"},
		{p.account.loginLifetime > 0, "LoginLifetime"},
	} {
		if other.has {
			problems = append(problems, fmt.Errorf("halogen: the %s panel has Guard and %s, which needs Laravel's session guard: drop one of the two", p.id, other.setter))
		}
	}

	return problems
}

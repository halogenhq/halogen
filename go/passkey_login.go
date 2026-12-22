package halogen

import (
	"cmp"
	"context"
	"errors"
	"fmt"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/middleware"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/schema"
)

// The W3C's well-known URL for passkey endpoints, which password managers read at the root of the panel's host.
const passkeyEndpointsPath = "/.well-known/passkey-endpoints"

// PasskeyLogin offers "Sign in with a passkey" on the login page, and the
// browser's passkey autofill in its login field: a passkey that the user
// added on their profile signs them in without a password, past the second
// factor, since it proves possession of the device and its biometric or PIN.
//
// {panel}/{login}/passkey answers the WebAuthn request options to a GET, 60
// a minute per network, and signs the user in from the assertion that a POST
// sends, under the login's Timebox and LoginRateLimit, when the panel's
// access ability lets them in. /.well-known/passkey-endpoints points password
// managers at the profile, where users add and remove passkeys: the first
// panel with a passkey login on a host answers it.
//
// The panel fails to boot without its login page, and without
// MultiFactorAuthentication's Passkeys.
func (p *Panel[U]) PasskeyLogin() *Panel[U] {
	p.engine.checks.sets("PasskeyLogin")
	p.engine.account.passkeyLogin = true

	return p
}

func (p *panel) passkeyLoginProblems() []error {
	if !p.account.passkeyLogin {
		return nil
	}
	var problems []error
	if p.account.withoutLogin {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has a passkey login and no login page, where its button shows: drop WithoutLogin", p.id))
	}
	if p.factors == nil || !p.factors.HasPasskeys() {
		problems = append(problems, fmt.Errorf("halogen: the %s panel has a passkey login but no passkeys, which users add on their profile: add accounts.NewMultiFactorAuthentication().Passkeys(accounts.NewPasskeyAuthentication())", p.id))
	}

	return problems
}

func (p *panel) passkeyLoginPath() string {
	return p.loginPath() + "/passkey"
}

func (p *panel) passkeyLoginURL(ctx context.Context) schema.Nullable[string] {
	if !p.account.passkeyLogin {
		return schema.Null[string]()
	}

	return schema.NewNullable(p.ownURL(ctx, p.passkeyLoginPath()))
}

func (p *panel) passkeyLoginRoutes(guest *routing.Router) {
	if !p.account.passkeyLogin {
		return
	}
	path := "/" + p.loginSlug() + "/passkey"
	// The login page asks for options as it opens, for the login field's autofill, so a network's visitors share one
	// a second.
	guest.Get(path, p.passkeyLoginOptions).Name("login.passkey").
		Middleware(middleware.ThrottlePerMinute(60).WithBucket("halogen.passkey-login"))
	guest.Post(path, p.passkeyLogin)
}

// A password manager asks for it without the user's cookies, at the root of the panel's host.
// A host has one, which the first of its panels with a passkey login answers.
func (p *panel) claimPasskeyEndpoints(app *laravel.Registrar) {
	p.account.passkeyEndpoints = p.account.passkeyLogin && registry.For(app).Claim(p.serving.domain, passkeyEndpointsPath)
}

func (p *panel) passkeyEndpointsRoute(route *routing.Router) {
	if !p.account.passkeyEndpoints {
		return
	}
	route.Get(passkeyEndpointsPath, p.passkeyEndpoints).Name("halogen." + p.id + ".passkey-endpoints").
		Middleware(middleware.ThrottlePerMinute(60).WithBucket("halogen.passkey-endpoints"))
}

func (p *panel) passkeyLoginOptions(r *web.Request) *web.Response {
	options, err := p.factors.StartPasskeyLogin(r, p.path, r.Session().ID())
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(options).WithHeader("Cache-Control", "no-store")
}

type passkeyAssertion struct {
	Credential string `json:"credential"`
	Remember   bool   `json:"remember"`
}

// A failure counts against the network's limit of failed logins, under the login's turn, and every answer waits out
// the login's timebox, so that an assertion of an unknown passkey answers after the time of a known one's.
func (p *panel) passkeyLogin(r *web.Request) *web.Response {
	started := time.Now()
	input, err := r.Bind[passkeyAssertion]()
	if err != nil {
		return web.Fail(err)
	}
	network := r.IPNetwork()
	bucket := "halogen.login.ip:" + network
	limit := *cmp.Or(p.loginRateLimit, &loginLimit)
	var user auth.Authenticatable
	var lockedOut *web.Response
	err = cache.Lock("halogen.login.turn:"+network, loginTurn).BlockRun(r, loginTurn, func(context.Context) error {
		if _, err := rate.Check(r, bucket, limit); err != nil {
			if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
				dispatch(r, Lockout{Panel: p.path, Login: passkeyFactor, IP: r.IP()})
				lockedOut = web.Invalid("credential", p.throttled(r, tooMany.RetryAfter))
				return nil
			}
			return err
		}
		found, err := p.factors.FinishPasskeyLogin(r, p.path, r.Session().ID(), input.Credential)
		if err != nil {
			return err
		}
		if found != nil {
			allowed, err := p.access.Allows(p.users.With(r, found))
			if err != nil || allowed {
				user = found
				return err
			}
		}

		if err := rate.Hit(r, bucket, limit); err != nil {
			return err
		}
		dispatch(r, LoginFailed{Panel: p.path, Login: passkeyFactor, Reason: refusalOf(found), IP: r.IP()})

		return nil
	})
	if err != nil {
		return web.Fail(err)
	}
	if lockedOut != nil {
		return lockedOut
	}
	p.waitOut(r, started)
	if user == nil {
		return web.Invalid("credential", p.trans(r, "auth.login.passkey.failed", nil))
	}

	// The passkey proved the device and its biometric or PIN, which the second factor asks for.
	return p.finishLogin(r, user, input.Remember)
}

// Where a password manager sends its user to add a passkey and to manage theirs. A tenant's profile is under the
// tenant, which a request without the user's cookies can't tell, so a panel with tenants points at its home, which
// leads the user to their tenant.
func (p *panel) passkeyEndpoints(r *web.Request) *web.Response {
	url := p.ownURL(r, p.path)
	if p.profile != nil && p.tenancy == nil {
		url = p.ownURL(r, strings.TrimSuffix(p.path, "/")+"/"+p.profile.path())
	}

	return web.JSON(map[string]string{"enroll": url, "manage": url}).WithHeader("Cache-Control", "public, max-age=3600")
}

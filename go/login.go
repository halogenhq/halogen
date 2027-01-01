package halogen

import (
	"cmp"
	"context"
	"errors"
	"net/http"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/event"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/turn"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// The panel's login page, at {path}/login, logs a user in with their login, such as their email
// address, and their password, when the panel's access ability lets them
// in: a user whom it refuses fails as a wrong password does. Each failure
// counts against two limits, the login's at five a minute from one network,
// and the network's whatever the login, at the panel's LoginRateLimit, and
// an attempt over either is refused on the login field with the seconds to
// wait, whatever its password, so that the form stays.

// A minute, as Laravel's login throttle allows, for a login from a network and for a network whatever the login.
var loginLimit = rate.PerMinute(5)

// The next login from the network waits as long for its turn.
const loginTurn = 10 * time.Second

// LoginRateLimit throttles the failed logins from one network, an IPv4
// address or an IPv6 /64, whatever login they try, to limit rather than five
// a minute, such as rate.PerMinute(10). Above it, every attempt from the
// network, a right password's too, is refused until the limit lets one
// through. A success doesn't count, so staff who share an office's address
// don't lock each other out. The network is the request's IP's: behind a
// load balancer, the application trusts it as a proxy, or every user shares
// its address.
func (p *Panel[U]) LoginRateLimit(limit rate.Limit) *Panel[U] {
	p.engine.checks.sets("LoginRateLimit")
	p.engine.loginRateLimit = &limit

	return p
}

func (p *panel) showLogin(r *web.Request) *web.Response {
	page := pages.AuthLogin{
		PasskeyLoginURL:         p.passkeyLoginURL(r),
		RequestPasswordResetURL: p.requestPasswordResetURL(r),
		RegistrationURL:         p.accounts.RegistrationURL(r),
		SocialProviders:         p.accounts.SocialButtons(r),
		IdleTimeout:             idleLogout(r),
		HasExpired:              accountsession.HasExpired(r.Session()),
	}
	if page.IdleTimeout != nil || page.HasExpired {
		// Each tab keeps a history of its own.
		inertia.ClearHistory(r)
	}
	if !p.accounts.WithoutPasswordLogin {
		form, err := p.account.pages.login.Form(r)
		if err != nil {
			return web.Fail(err)
		}
		if !p.remembers(true) {
			form = bind.Access{}.Without("remember").Form(form)
		}
		page.Form, page.URL = &form, new(p.loginURL(r))
	}
	page.IconNodes = icons.Prop(page.Form, page.SocialProviders)

	return pages.RenderInBrowser(r, page)
}

func (p *panel) requestPasswordResetURL(ctx context.Context) schema.Nullable[string] {
	if !p.passwordReset {
		return schema.Null[string]()
	}

	return schema.NewNullable(urls.To(ctx, p.basePath()+"/forgot-password"))
}

// An attempt answers once the timebox has passed, whether or not the account exists, so that its time tells nothing.
func (p *panel) login(r *web.Request) *web.Response {
	started := time.Now()
	input, authenticate, err := p.account.pages.login.Read(r)
	if err != nil {
		return web.Fail(err)
	}
	remember := p.remembers(input.Remember)

	// One bucket for the login from the network, and one for the network
	// whatever the login, so that a network can't try one password on many
	// accounts. The network's logins take turns through the check, the
	// password and the count, so that several at once can't all pass the
	// check before the first failure counts. A network is an IPv4 address or
	// an IPv6 /64, as the framework's own limits count.
	network := r.IPNetwork()
	buckets := []struct {
		key   string
		limit rate.Limit
	}{
		{"halogen.login:" + accountflows.LoginKey(input.Login) + "|" + network, loginLimit},
		{"halogen.login.ip:" + network, *cmp.Or(p.loginRateLimit, &loginLimit)},
	}
	var user auth.Authenticatable
	var lockedOut, refused *web.Response
	err = turn.Run(r, "halogen.login.turn:"+network, loginTurn, loginTurn, func(context.Context) error {
		for _, bucket := range buckets {
			if _, err := rate.Check(r, bucket.key, bucket.limit); err != nil {
				if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
					p.lockedOut(r, input.Login, tooMany.RetryAfter)
					lockedOut = web.Invalid(p.loginField, p.throttled(r, tooMany.RetryAfter))
					return nil
				}
				return err
			}
		}
		dispatch(r, auth.AttemptingLogin{Login: input.Login, Remember: remember})
		// The page's own check runs before the password, and its refusal
		// counts as a failed attempt.
		if err := authenticate(); err != nil {
			for _, bucket := range buckets {
				if err := rate.Hit(r, bucket.key, bucket.limit); err != nil {
					return err
				}
			}
			p.loginFailed(r, input.Login, nil, LoginFailureLoginPage)
			refused = web.Fail(err)
			return nil
		}
		found, err := p.users.Validate(r, input.Login, input.Password)
		invalid, isInvalid := errors.AsType[*web.InputError](err)
		if err != nil && !isInvalid {
			return err
		}
		if isInvalid && web.StatusOf(err) == http.StatusTooManyRequests {
			// Laravel's own limit, which failures on the application's login page count against too. It has dispatched
			// its event, and its message has the seconds.
			dispatch(r, Lockout{Panel: p.path, Login: input.Login, IP: r.IP()})
			lockedOut = web.Fail(invalid)
			return nil
		}
		// A user whom the panel's access ability refuses fails as a wrong
		// password does, so the login page tells no one who has an account.
		if found != nil {
			allowed, err := p.access.Allows(p.users.With(r, found))
			if err != nil || allowed {
				user = found
				return err
			}
		}
		for _, bucket := range buckets {
			if err := rate.Hit(r, bucket.key, bucket.limit); err != nil {
				return err
			}
		}
		p.loginFailed(r, input.Login, found, refusalOf(found))
		message := "auth.login.failed"
		if found != nil && config.From(r).App.Debug {
			message = "auth.login.refused"
		}
		refused = web.Invalid(p.loginField, p.trans(r, message, nil))

		return nil
	})
	if err != nil {
		return web.Fail(err)
	}
	if lockedOut != nil {
		return lockedOut
	}
	p.waitOut(r, started)
	if refused != nil {
		return refused
	}
	if err := rate.Clear(r, buckets[0].key); err != nil {
		return web.Fail(err)
	}
	return p.afterPassword(r, user, remember)
}

// Laravel's guard dispatches its events for a login of its own, and the panel checks the credentials apart from it.
func (p *panel) lockedOut(r *web.Request, login string, retryAfter time.Duration) {
	dispatch(r, Lockout{Panel: p.path, Login: login, IP: r.IP()})
	dispatch(r, auth.LoginThrottled{Login: login, IP: r.IP(), RetryAfter: retryAfter})
}

// The user is known only when the panel denied them, since Laravel tells no package whose password was wrong.
func (p *panel) loginFailed(r *web.Request, login string, user auth.Authenticatable, reason LoginFailure) {
	dispatch(r, LoginFailed{Panel: p.path, Login: login, Reason: reason, IP: r.IP()})
	dispatch(r, p.users.LoginFailed(user, login))
}

// denied is the user who proved who they are, or nil.
func refusalOf(denied auth.Authenticatable) LoginFailure {
	if denied == nil {
		return LoginFailureCredentials
	}

	return LoginFailurePanelAccess
}

func (p *panel) throttled(ctx context.Context, wait time.Duration) string {
	return p.transChoice(ctx, "auth.throttled", int(wholeSeconds(wait)))
}

// wholeSeconds is wait rounded up, and at least one second.
func wholeSeconds(wait time.Duration) int64 {
	return int64(max((wait+time.Second-1)/time.Second, 1))
}

func (p *panel) logout(r *web.Request) *web.Response {
	actor := auth.ID(r)
	if err := auth.Logout(r); err != nil {
		return web.Fail(err)
	}
	dispatch(r, LoggedOut{Panel: p.path, Actor: actor})
	inertia.ClearHistory(r)

	return p.redirectAcross(p.ownURL(r, p.loginPath()))
}

// A listener's failure, such as an audit log's, is reported rather than failing the request.
func dispatch(ctx context.Context, e any) {
	if logged, ok := e.(securityEvent); ok {
		logged.log(ctx)
	}
	if err := event.Dispatch(ctx, e); err != nil {
		laravel.Report(ctx, err)
	}
}

// The router takes /{tenant}/database-notifications and /database-notifications/{id} as equally specific.
func (p *panel) accountRoutes(_ *routing.Router, member *routing.Router) {
	p.userMenuRoutes(member).Name("user-menu.actions")
	p.consentRoutes(member)
	if p.tenancy == nil {
		p.ownRoutes(member)
		return
	}
	p.passwordRoutes(member)
	p.broadcastingRoutes(member)
	p.tenantGroup(member, func(route *routing.Router) {
		p.userMenuRoutes(route)
		p.ownRoutes(route)
	})
}

func (p *panel) ownRoutes(route *routing.Router) {
	p.passwordRoutes(route)
	p.notificationRoutes(route)
	p.queuedRunRoutes(route)
	p.broadcastingRoutes(route)
	p.aiAccountRoutes(route)
}

func (p *panel) passwordRoutes(route *routing.Router) {
	if p.profile != nil && !p.accounts.WithoutPasswordLogin {
		route.Put("/password", p.updatePassword)
		if !p.withoutDevices {
			route.Delete("/devices", p.logOutOtherDevices)
		}
	}
}

// A minute, through the password update and the fields that take the current password alike.
var currentPasswordLimit = rate.PerMinute(5)

type passwordUpdate struct {
	CurrentPassword string `json:"current_password"`
	Password        string `json:"password"`
}

func (p *panel) updatePassword(r *web.Request) *web.Response {
	if err := p.countPassword(r); err != nil {
		return web.Fail(err)
	}
	var form passwordUpdate
	if err := r.ValidateInto(&form, validate.Worded(
		rule.Field(&form.CurrentPassword, rule.Required),
		rule.Field(&form.Password, rule.Required, rule.Password, rule.Confirmed),
	)...); err != nil {
		return web.Fail(err)
	}
	if !auth.CheckPassword(r, form.CurrentPassword) {
		return web.Invalid("current_password", messages.Message(r, "validation.current_password"))
	}
	if err := auth.UpdatePassword(r, form.Password); err != nil {
		return web.Fail(err)
	}
	p.keepOtherUserTypes(r)
	dispatch(r, PasswordChanged{Panel: p.path, Actor: auth.ID(r), IP: r.IP()})
	NewNotification(p.trans(r, "auth.profile.password.updated", nil)).Status(schema.StatusSuccess).send(r)

	return web.Back()
}

// The store would delete the sessions of another type's user with the same ID. The password's hash ends this user's.
func (p *panel) keepOtherUserTypes(r *web.Request) {
	if registry.From(r).UserType(p.users.Type()) != "" {
		r.Session().DestroyOtherSessions("")
	}
}

func (p *panel) countPassword(r *web.Request) error {
	_, err := rate.Attempt(r, currentPasswordKey(r), currentPasswordLimit)
	if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
		p.throttledToast(r, tooMany)
	}

	return err
}

func currentPasswordKey(ctx context.Context) string {
	return "halogen.password:" + panelOf(ctx) + "|" + auth.ID(ctx)
}

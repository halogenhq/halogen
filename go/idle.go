package halogen

import (
	"context"
	"fmt"
	"net/http"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/session"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/maintenance"
	"halogenhq.dev/halogen/internal/panelsession"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/schema"
)

const shortestLoginLimit = 2 * time.Minute

// LoggedOutForInactivity is a user whom the panel logged out because they
// did nothing for as long as its IdleTimeout allows. It is dispatched as
// their browser next asks for a page or saves, so a browser that never comes
// back dispatches none.
type LoggedOutForInactivity struct {
	Panel string
	// Actor is the key of the user, or of the one who acted as them.
	Actor string
	IP    string
}

// LoginExpired is a user whom the panel logged out because their login lasted
// as long as its LoginLifetime allows. It is dispatched as their browser next
// asks for a page or saves, so a browser that never comes back dispatches
// none.
type LoginExpired struct {
	Panel string
	// Actor is the key of the user, or of the one who acted as them.
	Actor string
	IP    string
}

// IdleTimeout logs a user out once they have done nothing for limit, as
// IdleTimeout(15 * time.Minute) does, and warns them a minute before. Opening
// a page, saving and typing count. What a page loads by itself doesn't.
//
// A panel with a limit offers no "Remember me", and refuses a login that only
// a remember cookie made. An application with its own login page calls
// accounts.RecordLogin after it, which the limit counts from.
//
// The limit is two minutes at least. The panel fails to boot with one longer
// than SESSION_LIFETIME, which would end the login first. Only the host sets
// it.
func (p *Panel[U]) IdleTimeout(limit time.Duration) *Panel[U] {
	p.engine.checks.hostOnly("IdleTimeout")
	if limit < shortestLoginLimit {
		p.engine.checks.problem(fmt.Errorf("its IdleTimeout(%s) is under two minutes, and the panel warns the user a minute before: give it two or more", limit))
	}
	p.engine.account.idleTimeout = limit.Truncate(time.Second)

	return p
}

// LoginLifetime logs a user out once their login has lasted for limit,
// whatever they do, as LoginLifetime(12 * time.Hour) does, and warns them a
// minute before. The time counts from the login, as IdleTimeout's does, and
// confirming their password doesn't start it again.
//
// A panel with a limit offers no "Remember me", and refuses a login that only
// a remember cookie made. The limit is two minutes at least. Only the host
// sets it.
func (p *Panel[U]) LoginLifetime(limit time.Duration) *Panel[U] {
	p.engine.checks.hostOnly("LoginLifetime")
	if limit < shortestLoginLimit {
		p.engine.checks.problem(fmt.Errorf("its LoginLifetime(%s) is under two minutes, and the panel warns the user a minute before: give it two or more", limit))
	}
	p.engine.account.loginLifetime = limit.Truncate(time.Second)

	return p
}

func (p *panel) idleTimeoutProblem(lifetime time.Duration) error {
	if p.account.idleTimeout <= lifetime {
		return nil
	}

	return fmt.Errorf("halogen: the %s panel's session ends after %d minutes, before its IdleTimeout(%s): raise SESSION_LIFETIME, or lower the limit", p.id, lifetime/time.Minute, p.account.idleTimeout)
}

// A remembered login would outlast the limits.
func (p *panel) remembers(asked bool) bool {
	return asked && p.account.idleTimeout == 0 && p.account.loginLifetime == 0
}

// Whether a panel that the login opens has a limit, which the user's work in this one counts for.
func (p *panel) countsActivity(ctx context.Context) bool {
	// A guard of the host's opens the panel, and no login of the session's.
	return p.account.guard == nil && slices.ContainsFunc(registry.From(ctx).All(), func(registered registry.Panel) bool {
		other, ok := registered.(*panel)

		return ok && other.account.idleTimeout > 0 && other.users.Type() == p.users.Type()
	})
}

type loginEnd int

const (
	loginGoesOn loginEnd = iota
	loginIdled
	loginExpired
	// A remember cookie alone made the login, whose time nobody knows.
	loginUnknown
)

func (p *panel) loginEndOf(r *web.Request, user auth.Authenticatable, actor string) loginEnd {
	now := date.Now(r)
	activeAt, known := accountsession.ActiveAt(r.Session(), user, actor)
	idle, lifetime := p.account.idleTimeout, p.account.loginLifetime
	switch {
	case idle > 0 && !known:
		return loginUnknown
	case idle > 0 && now.Sub(activeAt) >= idle:
		return loginIdled
	case lifetime == 0:
		return loginGoesOn
	}
	switch loggedInAt, known := accountsession.LoggedInAt(r.Session(), user, actor); {
	case !known:
		return loginUnknown
	case now.Sub(loggedInAt) >= lifetime:
		return loginExpired
	}

	return loginGoesOn
}

// endIdleLogin counts the request as the user's activity, or ends the login that it came too late for. It runs right
// after the guard, so that the request goes on as a guest's.
func (p *panel) endIdleLogin(r *web.Request, next web.Next) *web.Response {
	user := p.users.Current(r)
	if _, held := maintenance.Held(r); held || user == nil || p.account.loginLifetime == 0 && !p.countsActivity(r) {
		return next(r)
	}
	now, actor := date.Now(r), accountflows.AtTheKeyboard(r)
	// One whom the application logs in for each request, as a test does, isn't in the session, though another user may
	// be, and is never idle. An impersonation and a change of password put them there, and their time counts from it.
	if !isInSession(r) {
		response := next(r)
		if isInSession(r) {
			accountsession.PutEntered(r.Session(), user, actor, now)
		}
		return response
	}
	isActivity := !panelsession.IsReadOnly(r) && !r.IsPrefetch()
	end := p.loginEndOf(r, user, actor)
	if end == loginGoesOn {
		if _, known := accountsession.ActiveAt(r.Session(), user, actor); known && isActivity {
			accountsession.PutActive(r.Session(), user, actor, now)
		}
		return next(r)
	}
	r = r.WithContext(panelsession.WithIdleLogout(r.Context()))
	// The session stays as it was, for the visit that follows.
	if end != loginUnknown && !isActivity {
		return panelsession.Unauthenticated(r)
	}
	if err := auth.LogoutCurrentDevice(r); err != nil {
		return web.Fail(err)
	}
	// A listener of the host's may ask for its panel, which the request hasn't entered yet.
	entered := context.WithValue(r.Context(), panelKey{}, p)
	switch end {
	case loginIdled:
		r.Session().Put(accountsession.IdleLogoutKey, int64(p.account.idleTimeout/time.Second))
		inertia.ClearHistory(r)
		dispatch(entered, LoggedOutForInactivity{Panel: p.path, Actor: actor, IP: r.IP()})
	case loginExpired:
		accountsession.PutExpired(r.Session())
		inertia.ClearHistory(r)
		dispatch(entered, LoginExpired{Panel: p.path, Actor: actor, IP: r.IP()})
	}
	response := next(r)
	// The next to log in here may be someone else.
	r.Session().Forget(p.intendedKey(), "url.intended")

	return response
}

func isInSession(r *web.Request) bool {
	id, ok := r.Session().Value[string](session.UserIDKey)

	return ok && id == auth.ID(r)
}

func (p *panel) idleRoutes(route *routing.Router) {
	reading(route).Get("/idle", p.showIdleStatus)
	route.Post("/idle", p.reportActivity)
}

// Of a login that endIdleLogin let through.
func (p *panel) showIdleStatus(r *web.Request) *web.Response {
	if p.account.idleTimeout == 0 && p.account.loginLifetime == 0 {
		return web.Abort(http.StatusNotFound)
	}
	var status schema.IdleStatus
	if left := p.account.idleTimeout; left > 0 {
		if at, known := accountsession.ActiveAt(r.Session(), p.users.Current(r), accountflows.AtTheKeyboard(r)); known {
			left -= date.Now(r).Sub(at)
		}
		status.SecondsLeft = new(wholeSeconds(left))
	}
	if p.account.loginLifetime > 0 {
		status.LoginSecondsLeft = new(wholeSeconds(p.loginLeft(r)))
	}

	return web.JSON(status).WithHeader("Cache-Control", "no-store")
}

// Whole for one whom the application logs in for each request.
func (p *panel) loginLeft(r *web.Request) time.Duration {
	left := p.account.loginLifetime
	if at, known := accountsession.LoggedInAt(r.Session(), p.users.Current(r), accountflows.AtTheKeyboard(r)); known {
		left -= date.Now(r).Sub(at)
	}

	return left
}

// The stack counted the request.
func (p *panel) reportActivity(r *web.Request) *web.Response {
	if !p.countsActivity(r) {
		return web.Abort(http.StatusNotFound)
	}

	return web.NoContent()
}

// The limit that ended this browser's last login, in seconds.
func idleLogout(r *web.Request) *int64 {
	limit, ok := r.Session().Value[int64](accountsession.IdleLogoutKey)
	if !ok {
		return nil
	}

	return &limit
}

func (p *panel) idleLogoutReason(r *web.Request) string {
	if accountsession.HasExpired(r.Session()) {
		return p.trans(r, "auth.login.expired", nil)
	}
	limit := idleLogout(r)
	if limit == nil {
		return ""
	}

	return p.transChoice(r, "auth.login.idle", int(*limit/60))
}

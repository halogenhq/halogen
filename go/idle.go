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

const shortestIdleTimeout = 2 * time.Minute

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
	if limit < shortestIdleTimeout {
		p.engine.checks.problem(fmt.Errorf("its IdleTimeout(%s) is under two minutes, and the panel warns the user a minute before: give it two or more", limit))
	}
	p.engine.account.idleTimeout = limit.Truncate(time.Second)

	return p
}

func (p *panel) idleTimeoutProblem(lifetime time.Duration) error {
	if p.account.idleTimeout <= lifetime {
		return nil
	}

	return fmt.Errorf("halogen: the %s panel's session ends after %d minutes, before its IdleTimeout(%s): raise SESSION_LIFETIME, or lower the limit", p.id, lifetime/time.Minute, p.account.idleTimeout)
}

// A remembered login would outlast the limit.
func (p *panel) remembers(asked bool) bool {
	return asked && p.account.idleTimeout == 0
}

// Whether a panel that the login opens has a limit, which the user's work in this one counts for.
func (p *panel) countsActivity(ctx context.Context) bool {
	return slices.ContainsFunc(registry.From(ctx).All(), func(registered registry.Panel) bool {
		other, ok := registered.(*panel)

		return ok && other.account.idleTimeout > 0 && other.users.Type() == p.users.Type()
	})
}

// endIdleLogin counts the request as the user's activity, or ends the login that it came too late for. It runs right
// after the guard, so that the request goes on as a guest's.
func (p *panel) endIdleLogin(r *web.Request, next web.Next) *web.Response {
	user := p.users.Current(r)
	if _, held := maintenance.Held(r); held || user == nil || !p.countsActivity(r) {
		return next(r)
	}
	limit, now, actor := p.account.idleTimeout, date.Now(r), accountflows.AtTheKeyboard(r)
	// One whom the application logs in for each request, as a test does, isn't in the session, though another user may
	// be, and is never idle. An impersonation and a change of password put them there, and their time counts from it.
	if !isInSession(r) {
		response := next(r)
		if isInSession(r) {
			accountsession.PutActive(r.Session(), user, actor, now)
		}
		return response
	}
	at, known := accountsession.ActiveAt(r.Session(), user, actor)
	isActivity := !panelsession.IsReadOnly(r) && !r.IsPrefetch()
	if limit == 0 || known && now.Sub(at) < limit {
		if isActivity && known {
			accountsession.PutActive(r.Session(), user, actor, now)
		}
		return next(r)
	}
	r = r.WithContext(panelsession.WithIdleLogout(r.Context()))
	// The session stays as it was, for the visit that follows.
	if known && !isActivity {
		return panelsession.Unauthenticated(r)
	}
	if err := auth.LogoutCurrentDevice(r); err != nil {
		return web.Fail(err)
	}
	if known {
		r.Session().Put(accountsession.IdleLogoutKey, int64(limit/time.Second))
		inertia.ClearHistory(r)
		// A listener of the host's may ask for its panel, which the request hasn't entered yet.
		dispatch(context.WithValue(r.Context(), panelKey{}, p), LoggedOutForInactivity{Panel: p.path, Actor: actor, IP: r.IP()})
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
	limit := p.account.idleTimeout
	if limit == 0 {
		return web.Abort(http.StatusNotFound)
	}
	left := limit
	if at, known := accountsession.ActiveAt(r.Session(), p.users.Current(r), accountflows.AtTheKeyboard(r)); known {
		left -= date.Now(r).Sub(at)
	}

	return web.JSON(schema.IdleStatus{SecondsLeft: max(int64((left+time.Second-1)/time.Second), 1)}).WithHeader("Cache-Control", "no-store")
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
	limit := idleLogout(r)
	if limit == nil {
		return ""
	}

	return p.transChoice(r, "auth.login.idle", int(*limit/60))
}

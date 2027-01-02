package halogen

import (
	"cmp"
	"context"
	"crypto/sha256"
	"encoding/hex"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/config"
	"go.laravel.com/inertia"
	"go.laravel.com/log"
	"go.laravel.com/middleware"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/compression"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/maintenance"
	"halogenhq.dev/halogen/internal/panelsession"
	"halogenhq.dev/halogen/internal/registry"
	"halogenhq.dev/halogen/internal/tenant"
	"halogenhq.dev/halogen/internal/turn"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// The panel's routes run Halogen's own middleware stack, never the
// application's web group: the application's web group may carry its own
// inertia.Middleware, and one Inertia middleware inside another answers a
// stale asset version with a 409 forever. So the panel registers its routes
// with Registrar.Bare and composes its stack from the parts of a session:
// the cookies' encryption and the session, then the user's guard, Inertia
// with the panel's own shared props and root view, Halogen's toasts, and
// the CSRF check, inside Inertia so that a page whose session expired goes
// back with a toast. Around the session, Write lets the requests that only
// read it run beside each other.
//
// The session's store is the one that SESSION_DRIVER chose, which Laravel
// for Go builds privately and puts only in the web stack's StartSession,
// with no public accessor for it (LG1). The panel reads the web stack
// through Registrar.Middleware: the change it registers there receives the
// application's *laravel.Middleware, which the application's own Middleware
// option then changes in place, and the panel reads the stack when the router
// asks for its routes, after both. A change that the application makes to its
// session's parts, such as ValidateCSRFToken's Except, so reaches the panel
// too. A web stack without a CSRF check leaves the panel the framework's own:
// no application turns it off for the panel by turning it off for its pages.

const errorPage = "Halogen/Error"

// The parts come from the application's final web stack, as it configured them.
func (p *panel) sessionStack() (session web.Stack, csrf web.Middleware) {
	csrf = middleware.ValidateCSRFToken{}
	writes := panelsession.Write{Reads: func(r *web.Request) bool { return isDiscussion(r) || isPartOfPage(r) }}
	if !p.sessionLock.without {
		writes.Lock = p.sessionLock.block
	}
	for _, part := range p.web.Web {
		switch part := part.(type) {
		case middleware.EncryptCookies:
			// The browser writes the panel's own cookies, which stay plain.
			session = append(session, middleware.EncryptCookies{Except: slices.Concat(part.Except, plainCookies)})
		case *middleware.EncryptCookies:
			session = append(session, middleware.EncryptCookies{Except: slices.Concat(part.Except, plainCookies)})
		case middleware.StartSession:
			session = append(session, web.MiddlewareFunc(p.holdForMaintenance), writes, panelsession.Start{Session: part}, middleware.PreventStaleDatabaseReads{})
		case *middleware.StartSession:
			session = append(session, web.MiddlewareFunc(p.holdForMaintenance), writes, panelsession.Start{Session: *part}, middleware.PreventStaleDatabaseReads{})
		case middleware.ValidateCSRFToken, *middleware.ValidateCSRFToken:
			csrf = part
		}
	}

	return session, csrf
}

// The builders' abilities find the panel's grants under it.
type panelKey = users.PanelKey

// The hidden value of the ID of the panel whose request dispatched a job.
const dispatchedPanel = "halogen.panel"

// The panel that serves ctx's request, or whose request dispatched ctx's job, and nil elsewhere.
func servingPanel(ctx context.Context) (*panel, error) {
	if p, ok := ctx.Value(panelKey{}).(*panel); ok {
		return p, nil
	}
	if id, ok := log.Hidden[string](ctx, dispatchedPanel); ok {
		return registeredPanel(ctx, id)
	}

	return nil, nil
}

// reading registers the routes that only read the session, which run beside each other and beside a write.
func reading(route *routing.Router) *routing.Router {
	return route.Without(panelsession.Write{})
}

// IsSessionReadOnly reports whether the panel's request of ctx only reads
// its session, so that what it would write there is lost: a reload that the
// page sends by itself, such as a poll or a deferred prop's, a Precognition
// request, a read that answers JSON, an upload or a broadcast channel's
// authorization. A visit that the user starts, such as a filter's, writes
// it. A panel's own middleware that writes the session asks first:
//
//	if !halogen.IsSessionReadOnly(r) {
//		r.Session().Put("last_page", r.FullURL())
//	}
func IsSessionReadOnly(ctx context.Context) bool {
	return panelsession.IsReadOnly(ctx)
}

// The panel's own Middleware runs last.
func (p *panel) stack() web.Stack {
	session, csrf := p.sessionStack()
	stack := append(web.Stack{web.WrapMiddleware(compression.Handler), web.MiddlewareFunc(p.sendContentSecurityPolicy)}, session...)
	if p.account.guard != nil {
		stack = append(stack, web.MiddlewareFunc(p.runGuard))
	} else {
		stack = append(stack, p.users.Session(p.loginField, p.web.Web), web.MiddlewareFunc(p.checkImpersonator), web.MiddlewareFunc(p.endIdleLogin))
	}
	stack = append(stack,
		web.MiddlewareFunc(panelsession.Loaded),
		panelsession.Ended{Opens: p.accounts.IsGuestRead},
		web.MiddlewareFunc(p.localize),
		web.MiddlewareFunc(p.tellLogin),
		web.MiddlewareFunc(p.caughtTenant),
		inertia.Middleware{
			RootView:       p.viewNamespace() + "::app",
			Share:          p.share,
			Version:        func(r *web.Request) string { return p.currentVersion(r) },
			ErrorPage:      errorPage,
			EncryptHistory: p.encryptHistory,
		},
		web.MiddlewareFunc(p.rootView),
		web.MiddlewareFunc(collectToasts),
		web.MiddlewareFunc(p.accounts.Scope),
		web.MiddlewareFunc(p.answerMaintenance),
	)
	stack = append(stack, web.MiddlewareFunc(p.refuseUnversioned), web.MiddlewareFunc(p.expirePage(csrf)))

	return append(stack, p.serving.middleware...)
}

// The panel's access rule may read the panel, which rootView puts on the context further in.
func (p *panel) checkImpersonator(r *web.Request, next web.Next) *web.Response {
	if err := p.accounts.CheckImpersonator(r.WithContext(context.WithValue(r.Context(), panelKey{}, p))); err != nil {
		return web.Fail(err)
	}

	return next(r)
}

// Whether the panel at path, where an impersonation started, is still one to start it from for the user on ctx. It may
// go on in another of the application's panels of the same users, p.
func (p *panel) impersonatesFrom(ctx context.Context, path string) (bool, error) {
	// Panels on hosts of their own may share the path.
	for _, registered := range append([]registry.Panel{p}, registry.From(ctx).All()...) {
		if origin, ok := registered.(*panel); ok && origin.path == path && origin.accounts.Impersonation && origin.users.Type() == p.users.Type() {
			return users.Check(origin.access.Check).Allows(context.WithValue(ctx, panelKey{}, origin))
		}
	}

	return false, nil
}

// tellLogin dispatches a login that the panel's own pages didn't make, once the panel lets its user in: one on a page of
// the application's, or of a remember cookie, which Laravel's guard logs in on one request. It runs before Inertia's
// middleware and the CSRF check, which may answer that request.
func (p *panel) tellLogin(r *web.Request, next web.Next) *web.Response {
	remembered := auth.ViaRemember(r)
	if user := p.users.Current(r); user != nil && (remembered || p.isUntoldLogin(r, user)) {
		in := r.WithContext(context.WithValue(r.Context(), panelKey{}, p))
		if p.authorizeAccess(in) == nil {
			actor := accountflows.AtTheKeyboard(r)
			accountsession.PutTold(r.Session(), user, actor)
			dispatch(in, LoggedIn{Panel: p.path, Actor: actor, IP: r.IP(), Remembered: remembered})
		}
	}

	return next(r)
}

func (p *panel) isUntoldLogin(r *web.Request, user auth.Authenticatable) bool {
	if _, held := maintenance.Held(r); held || panelsession.IsReadOnly(r) {
		return false
	}
	// One whom a test acts as isn't in the session.
	if p.account.guard == nil && !isInSession(r) || accountsession.WasTold(r.Session(), user, accountflows.AtTheKeyboard(r)) {
		return false
	}

	return p.factors == nil || !p.factors.IsEnabled(user) || accountflows.HasPassed(r, p.path, user)
}

// The impersonation link's route catches a tenant's unknown page of one segment, which ServeMux gives it over the tenant's
// fallback, so the tenant comes from its segment here, before Inertia shares the shell of the page's 404.
func (p *panel) caughtTenant(r *web.Request, next web.Next) *web.Response {
	if p.tenancy == nil || p.tenantOptions.domain != "" || p.tenantOptions.prefix != "" || r.PathValue("tenant") != "" {
		return next(r)
	}
	if segment := accountflows.CaughtPage(r); segment != "" {
		r.SetPathValue("tenant", segment)
	}

	return next(r)
}

// tenancy.URL reads how the panel routes its tenants outside a tenant too, as on the page that registers one.
func (p *panel) rootView(r *web.Request, next web.Next) *web.Response {
	p.rootViewData(r)
	// INERTIA_SSR is the application's, whose server may render its own pages alone.
	if len(p.ssr) == 0 {
		inertia.WithoutSSR(r)
	}

	res := next(r.WithContext(p.serves(r.Context())))
	if res.Cause() != nil && res.Status >= http.StatusInternalServerError {
		inertia.Share(r, "requestId", r.ID())
	}

	return askForScheme(res)
}

// What a write and a URL read of the panel that serves the request, and the jobs that the request dispatches carry.
func (p *panel) serves(ctx context.Context) context.Context {
	ctx = validate.WithChosen(context.WithValue(ctx, panelKey{}, p), chosenIn)
	ctx = validate.WithOffers(ctx, p.offers)
	ctx = log.WithHidden(ctx, dispatchedPanel, p.id)
	ctx = files.WithPDFs(ctx, p.basePath())
	ctx = bind.WithTenantUnique(ctx, p.tenantUnique)
	if p.tenancy != nil {
		ctx = tenant.WithRouting(ctx, p.tenantRouting())
	}

	return ctx
}

// An expired page's visit goes back with a toast, as Rust's PageExpired does, and other requests keep the 403.
func (p *panel) expirePage(csrf web.Middleware) func(r *web.Request, next web.Next) *web.Response {
	return func(r *web.Request, next web.Next) *web.Response {
		res := panelsession.ValidateCSRFToken(csrf, r, next)
		cause := res.Cause()
		if !errors.Is(cause, middleware.ErrCSRFTokenMismatch) {
			return res
		}
		if r.Header.Get("X-Inertia") != "" && !r.IsAttemptingPrecognition() && !p.errorNotifications.disabled {
			NewNotification(p.trans(r, "errors.expired", nil)).Status(schema.StatusDanger).send(r)

			return web.Back()
		}
		// Inertia renders the error page from this response, which keeps its
		// headers but not those that the error adds as the kernel renders it.
		if failure, ok := errors.AsType[interface {
			error
			Header() http.Header
		}](cause); ok {
			maps.Copy(res.Header, failure.Header())
		}

		return res
	}
}

// WithoutLogin, the guest goes to the application's route named login, under the framework's own intended key.
func (p *panel) authenticate(r *web.Request, next web.Next) *web.Response {
	if auth.Check(r) {
		return next(r)
	}
	if r.ExpectsJSON() {
		return web.Fail(auth.ErrUnauthenticated)
	}
	if p.account.withoutLogin {
		if r.Method == http.MethodGet && r.Header.Get("X-Inertia") != "" {
			return inertia.Location(r.FullURL())
		}
		// The framework would keep the URL to come back to in the session.
		if panelsession.IsReadOnly(r) {
			return web.Fail(web.Errorf(http.StatusUnauthorized, "Unauthenticated."))
		}
		// Inertia's error page would answer the failure before the kernel
		// asks the error for its response.
		if responder, ok := auth.ErrUnauthenticated.(web.Responder); ok {
			if res := responder.Respond(r); res != nil {
				return res
			}
		}
		return web.Fail(auth.ErrUnauthenticated)
	}

	return panelsession.Detour(r, p.intendedKey(), p.redirectAcross(p.ownURL(r, p.loginPath())))
}

// The panel's own key until Laravel Go lets middleware set its intended URL (LG13).
func (p *panel) intendedKey() string {
	return "halogen." + p.id + ".intended"
}

func (p *panel) guest(r *web.Request, next web.Next) *web.Response {
	if auth.Check(r) {
		return web.Redirect(urls.To(r, p.path))
	}

	return next(r)
}

// The shared props ask before the route does, so the ability answers once in a
// request for each user.
func (p *panel) authorizeAccess(r *web.Request) error {
	_, err := p.decided(r, auth.ID(r))

	return err
}

// Admits reports whether the panel's access ability lets user in, as at a
// login, for halogen's commands. A panel of other users lets none in.
func (p *panel) Admits(ctx context.Context, user auth.Authenticatable) (bool, error) {
	if reflect.TypeOf(user) != reflect.PointerTo(p.users.Type()) {
		return false, nil
	}

	return p.access.Allows(p.users.With(ctx, user))
}

// AuthorizationDenied is dispatched for a denial that a route answers with a toast too, which noteDenial marks.
func (p *panel) admit(r *web.Request, next web.Next) *web.Response {
	if by := accountflows.AtTheKeyboard(r); by != auth.ID(r) {
		r = r.WithContext(withOrigin(r.Context(), Origin{Kind: schema.ActivityOriginKindImpersonation, Impersonator: by}))
	}
	denied := func() {
		dispatch(r, AuthorizationDenied{Panel: p.path, Actor: auth.ID(r), Origin: OriginOf(r), Method: r.Method, Path: r.URL.Path})
	}
	if err := p.authorizeAccess(r); err != nil {
		if web.StatusOf(err) == http.StatusForbidden {
			denied()
		}
		return web.Fail(err)
	}
	noted := new(bool)
	res := next(r.WithContext(context.WithValue(r.Context(), denialKey{}, noted)))
	if res.Status == http.StatusForbidden || *noted {
		denied()
	}
	if refused, ok := errors.AsType[*refusal](res.Cause()); ok && res.Status == http.StatusForbidden && config.From(r).App.Debug {
		inertia.Share(r, "denial", refused.denial(r))
	}

	return res
}

type denialKey struct{}

func noteDenial(ctx context.Context) {
	if noted, ok := ctx.Value(denialKey{}).(*bool); ok {
		*noted = true
	}
}

// StartSession reads the whole session and writes it back, so of two writes that overlap the last would win (D38).
type sessionLock struct {
	without bool
	// 10 seconds each unless set.
	lock, wait *time.Duration
}

// As Laravel's Route::block().
const sessionLockDefault = 10 * time.Second

// SessionLock holds the lock that runs the page visits and writes of a
// session one at a time for at most lock, rather than 10 seconds: a request
// that runs longer lets the next one of its session in. The requests that
// only read the session, as IsSessionReadOnly tells, take no lock. A lock
// shorter than a second stops the boot.
func (p *Panel[U]) SessionLock(lock time.Duration) *Panel[U] {
	p.engine.checks.sets("SessionLock")
	if lock < time.Second {
		p.engine.checks.problem(fmt.Errorf("its SessionLock(%s) is shorter than a second, the least that a cache lock lasts: give it one or more", lock))
	}
	p.engine.sessionLock.lock = &lock

	return p
}

// SessionLockWait lets a page visit or a write wait at most wait for the
// lock that another of its session holds, rather than 10 seconds. One that
// doesn't get it in time answers 423 Locked with Retry-After: 1, and the
// renderer says so in a toast. A wait of zero answers at once, and a
// negative one stops the boot.
func (p *Panel[U]) SessionLockWait(wait time.Duration) *Panel[U] {
	p.engine.checks.sets("SessionLockWait")
	if wait < 0 {
		p.engine.checks.problem(fmt.Errorf("its SessionLockWait(%s) is negative: wait zero or more", wait))
	}
	p.engine.sessionLock.wait = &wait

	return p
}

// WithoutSessionLock lets the page visits and writes of one session
// overlap, as they do outside the panel: each writes back the whole session
// it read, so of two that overlap, the one that ends last undoes what the
// other wrote. Only the host sets it: the panel fails to boot when a plugin
// does.
func (p *Panel[U]) WithoutSessionLock() *Panel[U] {
	p.engine.checks.hostOnly("WithoutSessionLock")
	p.engine.sessionLock.without = true

	return p
}

// No cookie is no session to overlap, and the cookie driver keeps the session in the cookie, so neither locks.
func (l sessionLock) block(r *web.Request, next web.Next) *web.Response {
	settings := config.From(r).Session
	id, err := r.Cookie(settings.Cookie)
	if settings.Driver == "cookie" || err != nil || id.Value == "" {
		return next(r)
	}
	sum := sha256.Sum256([]byte(id.Value))
	// The ID is hashed, so that the cache never holds it.
	name := "halogen.session:" + hex.EncodeToString(sum[:])
	var res *web.Response
	err = turn.Run(r, name, *cmp.Or(l.lock, new(sessionLockDefault)), *cmp.Or(l.wait, new(sessionLockDefault)), func(context.Context) error {
		res = next(r)
		return nil
	})
	if timeout, ok := errors.AsType[*cache.LockTimeoutError](err); ok {
		return web.Fail(timeout).WithHeader("Retry-After", "1")
	}
	if err != nil && res == nil {
		return web.Fail(err)
	}
	if err != nil {
		r.Report(err)
	}

	return res
}

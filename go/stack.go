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

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/config"
	"go.laravel.com/inertia"
	"go.laravel.com/middleware"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/tenant"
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
// back with a toast.
//
// The session's store is the one that SESSION_DRIVER chose, which Laravel
// for Go builds privately and puts only in the web stack's StartSession,
// with no public accessor for it (LG1). The panel reads the web stack
// through Registrar.Middleware: the change it registers there receives the
// application's *laravel.Middleware, which the application's own Middleware
// option then changes in place, and the panel reads the stack when the router
// asks for its routes, after both. A change that the application makes to its
// session's parts, such as ValidateCSRFToken's Except, so reaches the panel
// too.

// errorPage is the page that an error answers a browser's visit with.
const errorPage = "Halogen/Error"

// sessionStack returns the parts of a session from the application's final
// web stack, in its order, EncryptCookies and StartSession, and its
// ValidateCSRFToken apart, as the application configured them.
func sessionStack(m *laravel.Middleware) (session web.Stack, csrf web.Middleware) {
	for _, part := range m.Web {
		switch part := part.(type) {
		case middleware.EncryptCookies:
			// The browser writes the panel's own cookies, which stay plain.
			session = append(session, middleware.EncryptCookies{Except: slices.Concat(part.Except, plainCookies)})
		case *middleware.EncryptCookies:
			session = append(session, middleware.EncryptCookies{Except: slices.Concat(part.Except, plainCookies)})
		case middleware.StartSession, *middleware.StartSession:
			session = append(session, part)
		case middleware.ValidateCSRFToken, *middleware.ValidateCSRFToken:
			csrf = part
		}
	}

	return session, csrf
}

// panelKey is the context key of the panel that a request is for.
type panelKey struct{}

// requestPanel is the panel that a request is for, as what its handlers
// call reads it from the request's context.
type requestPanel interface {
	// panelPath returns the panel's path, which its write events name.
	panelPath() string
	panelID() string
	// routeName returns the name of the route verb of the resource or the
	// page at slug.
	routeName(slug, verb string) string
	trans(ctx context.Context, key string, replace map[string]string) string
	pluginValues() []any
	// resourceOf returns the panel's resource of model, whose scope the
	// records that a relationship to model chooses keep to.
	resourceOf(model reflect.Type) (scopedResource, bool)
}

// panelPath returns the panel's path, such as /admin.
func (p *Panel[U]) panelPath() string {
	return p.path
}

// stack returns the panel's middleware stack, around every route of the
// panel: the Content Security Policy with the request's nonce, the
// application's session, which the session's lock holds from before
// StartSession reads it, the user's guard, the request's locale and time
// zone, Inertia, the root view's data, the request's toasts, the CSRF
// check, and last the panel's own Middleware.
func (p *Panel[U]) stack() web.Stack {
	session, csrf := sessionStack(p.web)
	if !p.sessionLock.without {
		at := slices.IndexFunc(session, func(part web.Middleware) bool {
			switch part.(type) {
			case middleware.StartSession, *middleware.StartSession:
				return true
			}
			return false
		})
		if at >= 0 {
			session = slices.Insert(session, at, web.Middleware(web.MiddlewareFunc(p.sessionLock.block)))
		}
	}
	stack := append(web.Stack{web.MiddlewareFunc(p.sendContentSecurityPolicy)}, session...)
	stack = append(stack,
		auth.Session[U]{Username: p.loginField},
		web.MiddlewareFunc(p.localize),
		inertia.Middleware{
			RootView:       p.viewNamespace() + "::app",
			Share:          p.share,
			Version:        func(*web.Request) string { return p.version },
			ErrorPage:      errorPage,
			EncryptHistory: p.encryptHistory,
		},
		web.MiddlewareFunc(p.rootView),
		web.MiddlewareFunc(collectToasts),
		web.MiddlewareFunc(p.accounts.Scope),
	)
	if csrf != nil {
		stack = append(stack, web.MiddlewareFunc(p.expirePage(csrf)))
	}

	return append(stack, p.serving.middleware...)
}

// rootView gives the root view what it reads beside the page, and the
// request the panel's path and how the panel routes its tenants, which
// tenancy.URL reads outside a tenant too, as the page that registers one
// does.
func (p *Panel[U]) rootView(r *web.Request, next web.Next) *web.Response {
	p.rootViewData(r)

	ctx := validate.WithChosen(context.WithValue(r.Context(), panelKey{}, requestPanel(p)), chosenIn)
	ctx = bind.WithTenantUnique(ctx, p.tenantUnique)
	if p.tenancy != nil {
		ctx = tenant.WithRouting(ctx, p.tenantRouting())
	}

	return askForScheme(next(r.WithContext(ctx)))
}

// expirePage runs the application's CSRF check, and answers an Inertia
// visit that it refuses, as from a page whose session expired, by going
// back with a toast that says nothing was saved, as Rust's PageExpired does.
// Any other request, a precognitive one and every request of a panel
// WithoutErrorNotifications keep the framework's 403, with the X-CSRF-Error
// header that tells it from a denial.
func (p *Panel[U]) expirePage(csrf web.Middleware) func(r *web.Request, next web.Next) *web.Response {
	return func(r *web.Request, next web.Next) *web.Response {
		res := csrf.Handle(r, next)
		cause := res.Cause()
		if !errors.Is(cause, middleware.ErrCSRFTokenMismatch) {
			return res
		}
		if r.Header.Get("X-Inertia") != "" && r.Header.Get("Precognition") == "" && !p.errorNotifications.disabled {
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

// authenticate lets a logged-in user through, and sends a guest to the
// panel's login page, keeping the page that a GET visit asked for, which
// the login returns them to. A request that expects JSON gets a 401.
//
// A panel WithoutLogin sends a guest to the application's login page, the
// route named login, as auth.ErrUnauthenticated answers, which keeps the
// page under the framework's own intended key for auth.RedirectIntended.
// That page is no Inertia page, so an Inertia visit loads the page in full
// first, which the application then takes there.
func (p *Panel[U]) authenticate(r *web.Request, next web.Next) *web.Response {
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
		// Inertia's error page would answer the failure before the kernel
		// asks the error for its response.
		if responder, ok := auth.ErrUnauthenticated.(web.Responder); ok {
			if res := responder.Respond(r); res != nil {
				return res
			}
		}
		return web.Fail(auth.ErrUnauthenticated)
	}
	if r.Method == http.MethodGet && !r.IsPrefetch() && r.HasSession() {
		r.Session().Put(p.intendedKey(), r.FullURL())
	}

	return p.redirectAcross(p.ownURL(r, p.loginPath()))
}

// intendedKey is the session key of the page that a guest asked for, which
// is the panel's own until Laravel for Go lets middleware set its intended
// URL (LG13).
func (p *Panel[U]) intendedKey() string {
	return "halogen." + p.id + ".intended"
}

// guest lets a guest through to the login pages, and sends a logged-in user
// to the panel.
func (p *Panel[U]) guest(r *web.Request, next web.Next) *web.Response {
	if auth.Check(r) {
		return web.Redirect(urls.To(r, p.path))
	}

	return next(r)
}

// admit lets the users in whom the panel's access ability allows, after
// authenticate has sent a guest to log in, and dispatches
// AuthorizationDenied for a user whom it turns away, for a 403 that the
// route answers them, and for a denial that the route answers otherwise,
// as a write that goes back with the denial as a toast.
func (p *Panel[U]) admit(r *web.Request, next web.Next) *web.Response {
	denied := func() {
		dispatch(r, AuthorizationDenied{Panel: p.path, Actor: auth.ID(r), Method: r.Method, Path: r.URL.Path})
	}
	if err := auth.Authorize(r, p.access()); err != nil {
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

	return res
}

// denialKey is the context key of whether a route answered a denial
// otherwise than with a 403.
type denialKey struct{}

// noteDenial marks the request on ctx as denied, for a route that answers
// its 403 otherwise, so that admit still dispatches AuthorizationDenied.
func noteDenial(ctx context.Context) {
	if noted, ok := ctx.Value(denialKey{}).(*bool); ok {
		*noted = true
	}
}

// sessionLock runs one request of a session at a time, as Laravel's
// Route::block() and its session.block option do (D38): StartSession reads
// the whole session before a request and writes it back after, so of two
// requests of one session that overlap, such as a save and a list's poll,
// the one that ends last would undo what the other wrote, such as a toast or
// a logout. The lock, named after the session's ID, lives in the default
// cache store, which every process of the application must share.
type sessionLock struct {
	without bool
	// lock is how long a request holds the lock at most, and wait how long
	// the next waits for it, each 10 seconds unless set.
	lock, wait *time.Duration
}

// sessionLockDefault is how long a session's lock lasts, and how long a
// request waits for it, as Laravel's Route::block().
const sessionLockDefault = 10 * time.Second

// SessionLock holds the lock that runs one request of a session at a time
// for at most lock, rather than 10 seconds: a request that runs longer lets
// the next request of its session in. A lock shorter than a second stops
// the boot.
func (p *Panel[U]) SessionLock(lock time.Duration) *Panel[U] {
	p.checks.sets("SessionLock")
	if lock < time.Second {
		p.checks.problem(fmt.Errorf("its SessionLock(%s) is shorter than a second, the least that a cache lock lasts: give it one or more", lock))
	}
	p.sessionLock.lock = &lock

	return p
}

// SessionLockWait lets a request wait at most wait for the lock that
// another request of its session holds, rather than 10 seconds. A request
// that doesn't get it in time answers 423 Locked with Retry-After: 1, after
// which the renderer sends a visit once more. A wait of zero answers at
// once, and a negative one stops the boot.
func (p *Panel[U]) SessionLockWait(wait time.Duration) *Panel[U] {
	p.checks.sets("SessionLockWait")
	if wait < 0 {
		p.checks.problem(fmt.Errorf("its SessionLockWait(%s) is negative: wait zero or more", wait))
	}
	p.sessionLock.wait = &wait

	return p
}

// WithoutSessionLock lets the requests of one session overlap, as they do
// outside the panel: each writes back the whole session it read, so of two
// that overlap, the one that ends last undoes what the other wrote.
func (p *Panel[U]) WithoutSessionLock() *Panel[U] {
	p.checks.sets("WithoutSessionLock")
	p.sessionLock.without = true

	return p
}

// block holds the lock of the request's session around next, which starts
// the session: a request without a session cookie has nothing to overlap,
// and the cookie driver keeps the session in the cookie itself, so neither
// takes one. A request that doesn't get the lock within the wait answers
// 423 with Retry-After, before its session starts, so it writes none.
func (l sessionLock) block(r *web.Request, next web.Next) *web.Response {
	settings := config.From(r).Session
	id, err := r.Cookie(settings.Cookie)
	if settings.Driver == "cookie" || err != nil || id.Value == "" {
		return next(r)
	}
	sum := sha256.Sum256([]byte(id.Value))
	// The ID is hashed, so that the cache never holds it.
	lock := cache.Lock("halogen.session:"+hex.EncodeToString(sum[:]), *cmp.Or(l.lock, new(sessionLockDefault)))
	var res *web.Response
	err = lock.BlockRun(r, *cmp.Or(l.wait, new(sessionLockDefault)), func(context.Context) error {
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

package halogen

import (
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/middleware"
	"go.laravel.com/web"
)

// The panel's routes run Halogen's own middleware stack, never the
// application's web group: the application's web group may carry its own
// inertia.Middleware, and one Inertia middleware inside another answers a
// stale asset version with a 409 forever. So the panel registers its routes
// with Registrar.Bare and composes its stack from the parts of a session:
// the cookies' encryption, the session and the CSRF check, then the user's
// guard, Inertia with the panel's own shared props and root view, and
// Halogen's toasts.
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
// web stack, in its order: EncryptCookies, StartSession and
// ValidateCSRFToken, as the application configured them.
func sessionStack(m *laravel.Middleware) web.Stack {
	var stack web.Stack
	for _, part := range m.Web {
		switch part.(type) {
		case middleware.EncryptCookies, *middleware.EncryptCookies,
			middleware.StartSession, *middleware.StartSession,
			middleware.ValidateCSRFToken, *middleware.ValidateCSRFToken:
			stack = append(stack, part)
		}
	}

	return stack
}

// stack returns the panel's middleware stack, around every route of the
// panel: the application's session, the user's guard, Inertia, the root
// view's data and the request's toasts.
func (p *Panel[U]) stack() web.Stack {
	return append(sessionStack(p.web),
		auth.Session[U]{Username: p.loginField},
		inertia.Middleware{
			RootView:  p.viewNamespace() + "::app",
			Share:     p.share,
			Version:   func(*web.Request) string { return p.version },
			ErrorPage: errorPage,
		},
		web.MiddlewareFunc(p.rootView),
		web.MiddlewareFunc(collectToasts),
	)
}

// rootView gives the root view what it reads beside the page: the
// renderer's vendor namespace and the panel's locale.
func (p *Panel[U]) rootView(r *web.Request, next web.Next) *web.Response {
	inertia.ViewData(r, "assets", vendorNamespace(p.renderer))
	inertia.ViewData(r, "locale", locale)

	return next(r)
}

// admit lets the users in whom the panel's access ability allows, after
// auth.Authenticate has sent a guest to log in.
func (p *Panel[U]) admit(r *web.Request, next web.Next) *web.Response {
	if err := auth.Authorize(r, p.access); err != nil {
		return web.Fail(err)
	}

	return next(r)
}

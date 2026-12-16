package halogen

import "go.laravel.com/web"

// Middleware adds middleware to every route of the panel, its login page
// included, such as Laravel for Go's CacheHeaders:
//
//	panel.Middleware(middleware.CacheHeaders{Private: true, NoCache: true})
//
// It runs after Halogen's own, inside the session, the locale, Inertia,
// the CSRF check and the Content Security Policy, so it may read the
// request's user, locale and nonce.
func (p *Panel[U]) Middleware(middleware ...web.Middleware) *Panel[U] {
	p.engine.serving.middleware = append(p.engine.serving.middleware, middleware...)

	return p
}

// AuthMiddleware adds middleware to the routes of the panel's members,
// which runs once the panel has let the user in, before the email
// verification and the second factor's checks, and on the reads that a
// panel with GuestAccess opens to guests. It runs inside the panel's
// Middleware.
func (p *Panel[U]) AuthMiddleware(middleware ...web.Middleware) *Panel[U] {
	p.engine.serving.authMiddleware = append(p.engine.serving.authMiddleware, middleware...)

	return p
}

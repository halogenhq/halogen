package halogen

import (
	"net/http"
	"strings"

	"go.laravel.com/cookie"
	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/maintenance"
	"halogenhq.dev/halogen/schema"
)

// Before the session and anything that reads the user: a held request is a guest's, so that it answers while a
// migration changes the users' table.
func (p *panel) holdForMaintenance(r *web.Request, next web.Next) *web.Response {
	mode, down, err := maintenance.Current(r)
	if err != nil {
		return web.Fail(err)
	}
	if !down {
		return next(r)
	}
	secret := strings.TrimPrefix(strings.TrimPrefix(r.URL.Path, p.basePath()), "/")
	if r.Method == http.MethodGet && mode.IsSecret(secret) {
		return web.Redirect(p.ownURL(r, p.path)).WithCookie(cookie.New(maintenance.Cookie, mode.Bypass(r), maintenance.BypassFor))
	}
	if sent, err := r.Cookie(maintenance.Cookie); err == nil && mode.IsBypassed(r, sent.Value) {
		return next(r)
	}

	return next(r.WithContext(maintenance.Hold(p.users.With(r.Context(), nil), mode)))
}

// The page takes the route's place, before the CSRF check, so that a save gets it rather than a 419.
func (p *panel) answerMaintenance(r *web.Request, next web.Next) *web.Response {
	mode, held := maintenance.Held(r)
	if !held {
		return next(r)
	}
	if r.Header.Get("X-Inertia") == "" && r.ExpectsJSON() {
		return mode.Answer(web.JSON(map[string]string{"message": p.trans(r, "errors.service_unavailable", nil)}))
	}
	inertia.WithoutSSR(r)

	return mode.Answer(inertia.Render(errorPage, inertia.Props{"error": schema.PageError{Status: http.StatusServiceUnavailable}}))
}

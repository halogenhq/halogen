// Package middleware holds the middleware that writes the session for
// docs/panels/index.md.
package middleware

//#region panels/index/session-read-only
import (
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
)

// RememberLastPage keeps the page that the user opened last.
type RememberLastPage struct{}

func (RememberLastPage) Handle(r *web.Request, next web.Next) *web.Response {
	if !halogen.IsSessionReadOnly(r) {
		r.Session().Put("last_page", r.FullURL())
	}

	return next(r)
}

//#endregion panels/index/session-read-only

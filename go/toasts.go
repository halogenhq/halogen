package halogen

import (
	"context"
	"sync"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

// Toasts are collected on the request, in the order a request sends them,
// and flashed together as the toasts array once its handler returns, so that
// a save's toast and the toast of a hook beside it both reach the page that
// the request leads to.

type toastsKey struct{}

type toasts struct {
	mu   sync.Mutex
	list []schema.Notification
}

func collectToasts(r *web.Request, next web.Next) *web.Response {
	collected := &toasts{}
	r = r.WithContext(context.WithValue(r.Context(), toastsKey{}, collected))
	response := next(r)
	if len(collected.list) > 0 {
		inertia.Flash(r, "toasts", collected.list)
		if nodes := icons.Of(collected.list); nodes != nil {
			inertia.Flash(r, "iconNodes", nodes)
		}
	}

	return response
}

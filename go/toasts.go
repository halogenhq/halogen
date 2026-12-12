package halogen

import (
	"context"
	"sync"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// Toasts are collected on the request, in the order a request sends them,
// and flashed together as the toasts array once its handler returns, so that
// a save's toast and the toast of a hook beside it both reach the page that
// the request leads to.

// toastsKey is the context key of the request's toasts.
type toastsKey struct{}

// toasts are the toasts that a request has sent.
type toasts struct {
	mu   sync.Mutex
	list []schema.Notification
}

// collectToasts gives the request a list of toasts and flashes the toasts
// that its handler sent, all together.
func collectToasts(r *web.Request, next web.Next) *web.Response {
	collected := &toasts{}
	r = r.WithContext(context.WithValue(r.Context(), toastsKey{}, collected))
	response := next(r)
	if len(collected.list) > 0 {
		inertia.Flash(r, "toasts", collected.list)
	}

	return response
}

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
	// The undo that the last toast offers.
	undo *schema.ToolUndo
}

// An offeredToast is a toast with its actions, and which of them undoes the run.
type offeredToast struct {
	toast schema.Notification
	undo  *schema.ToolUndo
}

// keptToast is the toast that send sends with its Undo, kept for a caller that shows it in place of the flash, such as
// the assistant's step, which keeps it, so it has no timer. A toast that offers nothing is nil.
func keptToast(r *web.Request, send func(r *web.Request) error) (*offeredToast, error) {
	kept := &toasts{}
	if err := send(r.WithContext(context.WithValue(r.Context(), toastsKey{}, kept))); err != nil || len(kept.list) == 0 {
		return nil, err
	}
	toast := kept.list[len(kept.list)-1]
	if len(toast.Actions) == 0 {
		return nil, nil
	}
	toast.Duration = nil

	return &offeredToast{toast: toast, undo: kept.undo}, nil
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

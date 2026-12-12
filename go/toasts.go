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

// Notification is a toast that a request sends to the page it leads to.
type Notification struct {
	toast schema.Notification
}

// NewNotification returns a toast with title, a success unless Status sets
// otherwise.
func NewNotification(title string) *Notification {
	return &Notification{toast: schema.Notification{Title: title, Status: StatusSuccess}}
}

// Body sets the text under the toast's title.
func (n *Notification) Body(body string) *Notification {
	n.toast.Body = &body

	return n
}

// Status sets how the toast reads: a success, a warning, a danger or an
// information.
func (n *Notification) Status(status Status) *Notification {
	n.toast.Status = status

	return n
}

// Actions adds links under the toast, such as the View page of the record
// that it names.
func (n *Notification) Actions(actions ...*NotificationAction) *Notification {
	for _, action := range actions {
		n.toast.Actions = append(n.toast.Actions, action.action)
	}

	return n
}

// NotificationAction is a link under a toast.
type NotificationAction struct {
	action schema.Action
}

// NewNotificationAction returns a link labelled label, named by the naming
// rule from it, which URL points somewhere.
func NewNotificationAction(label string) *NotificationAction {
	return &NotificationAction{action: schema.Action{Name: Kebab(label), Label: label}}
}

// URL sets the page that the link opens.
func (a *NotificationAction) URL(url string) *NotificationAction {
	a.action.URL = &url

	return a
}

// Send adds the toast to the request's toasts, which ctx carries on a
// panel's routes. Outside one, it does nothing.
func (n *Notification) Send(ctx context.Context) {
	collected, ok := ctx.Value(toastsKey{}).(*toasts)
	if !ok {
		return
	}
	collected.mu.Lock()
	defer collected.mu.Unlock()
	collected.list = append(collected.list, n.toast)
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

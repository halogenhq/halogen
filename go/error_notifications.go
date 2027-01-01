package halogen

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"strconv"

	"go.laravel.com/config"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/accountsession"
	"halogenhq.dev/halogen/schema"
)

type errorNotifications struct {
	disabled bool
	statuses map[int]wording
}

type wording struct {
	title, body i18n.Label
}

// ErrorNotification words the toast of a request that fails with status,
// in place of Halogen's own, as Filament's registerErrorNotification does,
// in the request's language:
//
//	panel.ErrorNotification(http.StatusRequestEntityTooLarge, "Too large to save", "Attach files under 16 MB.")
//
// A failed save shows the toast and keeps its form, and so does a request
// that the server refused before the panel saw it, such as a body over the
// limit (413), a method that the route doesn't take (405) or a timeout
// (503). An error with a message of its own for the user, such as a
// policy's denial or web.Errorf(http.StatusConflict, …), keeps it.
//
// The panel fails to boot when status isn't an error's, or is 422, whose
// fields show their own errors.
func (p *Panel[U]) ErrorNotification[T, B i18n.Words](status int, title T, body B) *Panel[U] {
	if status < http.StatusBadRequest || status > 599 || status == http.StatusUnprocessableEntity {
		p.engine.checks.problem(fmt.Errorf("ErrorNotification(%d, …) words no toast: a toast tells of a failed request, other than 422, whose fields show their errors", status))
	}
	if p.engine.errorNotifications.statuses == nil {
		p.engine.errorNotifications.statuses = map[int]wording{}
	}
	p.engine.errorNotifications.statuses[status] = wording{title: i18n.LabelOf(title), body: i18n.LabelOf(body)}

	return p
}

// WithoutErrorNotifications lets a failed request render as it would
// without the panel's toasts: a failed save as the error page, an expired
// page as the framework's 403 with its X-CSRF-Error header, and a request
// that the server refused before the panel saw it as Inertia's error
// dialog.
func (p *Panel[U]) WithoutErrorNotifications() *Panel[U] {
	p.engine.errorNotifications.disabled = true

	return p
}

func (n errorNotifications) worded(ctx context.Context) map[string]schema.ErrorNotification {
	toasts := make(map[string]schema.ErrorNotification, len(n.statuses))
	for status, worded := range n.statuses {
		toasts[strconv.Itoa(status)] = schema.ErrorNotification{Title: worded.title.Message(ctx), Body: new(worded.body.Message(ctx))}
	}

	return toasts
}

// A server's error is reported, and its toast tells its message only under APP_DEBUG.
func (p *panel) failure(r *web.Request, err error) *web.Response {
	status := web.StatusOf(err)
	// The account scope sends a refusal with a destination to the confirm page.
	scope := accountsession.From(r)
	confirms := status == http.StatusLocked && scope != nil && scope.Destination != ""
	if p.errorNotifications.disabled || confirms || errors.Is(err, errVersionMissing) {
		return web.Fail(err)
	}
	if status == http.StatusForbidden {
		noteDenial(r)
	}
	var toast *Notification
	switch {
	case status == http.StatusNotFound:
		toast = p.errorNotifications.toast(r, status, p.trans(r, "resources.missing", nil))
	case status >= http.StatusInternalServerError:
		r.Report(err)
		toast = p.errorNotifications.toast(r, status, p.trans(r, "resources.failed", nil))
		// A production toast never tells it, since it may name a table, a
		// query or a value.
		if config.From(r).App.Debug {
			toast.Body(err.Error())
		}
		toast.toast.RequestID = new(r.ID())
	case status == http.StatusForbidden && isUnexplained(web.PublicMessage(r, err)):
		toast = p.errorNotifications.toast(r, status, p.trans(r, "errors.forbidden", nil))
	default:
		toast = NewNotification(web.PublicMessage(r, err))
	}
	toast.Status(schema.StatusDanger).send(r)

	return web.Back()
}

func (n errorNotifications) toast(ctx context.Context, status int, title string) *Notification {
	worded, ok := n.statuses[status]
	if !ok {
		return NewNotification(title)
	}

	return NewNotification(worded.title.Message(ctx)).Body(worded.body.Message(ctx))
}

// isUnexplained reports whether a 403 says no more than a policy's plain no or a 403 without a message does.
func isUnexplained(message string) bool {
	return message == "This action is unauthorized." || message == http.StatusText(http.StatusForbidden)
}

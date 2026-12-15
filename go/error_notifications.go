package halogen

import (
	"context"
	"fmt"
	"net/http"
	"strconv"

	"go.laravel.com/config"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/schema"
)

// errorNotifications is how the panel tells of a failed request: a toast
// that keeps the page, as Filament's error notifications do, rather than an
// error page or Inertia's error dialog. It is on unless disabled, with the
// panel's own wording of a status in statuses.
type errorNotifications struct {
	disabled bool
	statuses map[int]wording
}

// wording is the title and the body that the panel gives a status's toast.
type wording struct {
	title, body i18n.Label
}

// ErrorNotification words the toast of a request that fails with status,
// in place of Halogen's own, as Filament's registerErrorNotification does,
// with words or with a catalog's labels:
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
		p.checks.problem(fmt.Errorf("ErrorNotification(%d, …) words no toast: a toast tells of a failed request, other than 422, whose fields show their errors", status))
	}
	if p.errorNotifications.statuses == nil {
		p.errorNotifications.statuses = map[int]wording{}
	}
	p.errorNotifications.statuses[status] = wording{title: i18n.LabelOf(title), body: i18n.LabelOf(body)}

	return p
}

// WithoutErrorNotifications lets a failed request render as it would
// without the panel's toasts: a failed save as the error page, an expired
// page as the framework's 403 with its X-CSRF-Error header, and a request
// that the server refused before the panel saw it as Inertia's error
// dialog.
func (p *Panel[U]) WithoutErrorNotifications() *Panel[U] {
	p.errorNotifications.disabled = true

	return p
}

// shareErrorNotifications gives panel, the shared prop, the panel's wording
// of each status in the request's locale, which the renderer uses for the
// requests that fail outside a page, and whether it has no error
// notifications.
func (p *Panel[U]) shareErrorNotifications(ctx context.Context, panel *schema.Panel) {
	if len(p.errorNotifications.statuses) > 0 {
		panel.ErrorNotifications = make(map[string]schema.ErrorNotification, len(p.errorNotifications.statuses))
		for status, worded := range p.errorNotifications.statuses {
			panel.ErrorNotifications[strconv.Itoa(status)] = schema.ErrorNotification{Title: worded.title.Message(ctx), Body: new(worded.body.Message(ctx))}
		}
	}
	if p.errorNotifications.disabled {
		panel.WithoutErrorNotifications = new(true)
	}
}

// failure answers a request that failed, other than with invalid input, by
// going back with a danger toast, so that the page and its form stay: a
// missing record and a server's error, which it reports, in the panel's
// wording of their status or else Halogen's, and any other failure, such as
// a policy's denial or a hook's conflict, in its own message for the user.
// Under APP_DEBUG, a server error's toast tells its message. A panel
// WithoutErrorNotifications answers the failure as the framework does.
func (p *Panel[U]) failure(r *web.Request, err error) *web.Response {
	if p.errorNotifications.disabled {
		return web.Fail(err)
	}
	status := web.StatusOf(err)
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
	default:
		toast = NewNotification(web.PublicMessage(r, err))
	}
	toast.Status(schema.StatusDanger).send(r)

	return web.Back()
}

// toast returns the toast of a request that failed with status: the
// panel's wording of the status, or else title.
func (n errorNotifications) toast(ctx context.Context, status int, title string) *Notification {
	worded, ok := n.statuses[status]
	if !ok {
		return NewNotification(title)
	}

	return NewNotification(worded.title.Message(ctx)).Body(worded.body.Message(ctx))
}

package action

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
)

// Result is what an action's run leads to: its toast, and the page it goes
// to, back to the page it ran from unless Redirect sets one.
type Result struct {
	notification *halogen.Notification
	redirect     string
}

// Success returns a run's result whose toast is a success titled title, as
// in Success("Published.").
func Success(title string) *Result {
	return &Result{notification: halogen.NewNotification(title).Status(halogen.StatusSuccess)}
}

// Danger returns a run's result whose toast is a danger titled title, for a
// run that did nothing that the user asked for.
func Danger(title string) *Result {
	return &Result{notification: halogen.NewNotification(title).Status(halogen.StatusDanger)}
}

// Notify returns a run's result whose toast is notification, with the
// status, body and duration it sets.
func Notify(notification *halogen.Notification) *Result {
	return &Result{notification: notification}
}

// None returns a run's result with no toast of its own: the panel then shows
// its own, such as a bulk action's summary.
func None() *Result {
	return &Result{}
}

// Redirect goes to url once the action has run, such as the record's edit
// page.
func (r *Result) Redirect(url string) *Result {
	r.redirect = url

	return r
}

// bound returns the result as the panel reads it.
func (r *Result) bound() *bind.Result {
	if r == nil {
		return &bind.Result{}
	}
	result := &bind.Result{Redirect: r.redirect}
	if r.notification != nil {
		toast := r.notification.Toast()
		result.Notification = &toast
		result.Send = r.notification.Send
	}

	return result
}

// Skip skips one record of a bulk action's run for reason, which the toast
// groups the records by: the record's writes roll back, and its outcome is
// rejected.
//
//	if post.Stage != models.StageReady {
//		return action.Skip("not ready")
//	}
func Skip(reason string) error {
	return &bind.Skip{Reason: reason}
}

// Fail fails one record of a bulk action's run for reason, as Skip skips
// one: its writes roll back, and its outcome is failed.
func Fail(reason string) error {
	return &bind.Fail{Reason: reason}
}

package action

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"io"
	"reflect"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// Result is what an action's run leads to: its toast, and the page it goes
// to, back to the page it ran from unless Redirect sets one, or the file it
// downloads, or the values it reveals.
type Result struct {
	notification *schema.Notification
	notifier     Notification
	redirect     string
	leads        bind.Leads
	download     *bind.File
	revealed     *RevealedValues
	partial      *bind.Partial
	data         jsontext.Value
	dataErr      error
	undo         reflect.Type
}

// Success returns a run's result whose toast is a success titled title, as
// in Success("Published.").
func Success(title string) *Result {
	return &Result{notification: &schema.Notification{Title: title, Status: schema.StatusSuccess}}
}

// Danger returns a run's result whose toast is a danger titled title, for a
// run that did nothing that the user asked for.
func Danger(title string) *Result {
	return &Result{notification: &schema.Notification{Title: title, Status: schema.StatusDanger}}
}

// Notification is a run's toast, such as a *halogen.Notification.
type Notification interface {
	// Toast returns the toast as the page of the request on ctx receives
	// it, in that request's locale.
	Toast(ctx context.Context) schema.Notification
}

// Notify returns a run's result whose toast is notification, with the
// status, body and duration it sets. A nil notification, or a nil
// *halogen.Notification, shows no toast of its own, as None does.
func Notify(notification Notification) *Result {
	if value := reflect.ValueOf(notification); !value.IsValid() || value.Kind() == reflect.Pointer && value.IsNil() {
		return None()
	}

	return &Result{notifier: notification}
}

// None returns a run's result with no toast of its own: the panel then shows
// its own, such as a bulk action's summary.
func None() *Result {
	return &Result{}
}

// Download returns a run's result that answers with the file name, which
// write writes as the browser saves it, such as a statement streamed from
// the records it reads, while the page stays. Only an action whose Definition
// sets Downloads or Openable answers with one: the panel fails the run of any
// other with a 500. A download shows no toast. An action that finds nothing to
// put in its file returns a toast in its place.
func Download(name string, write func(w io.Writer) error) *Result {
	return &Result{download: &bind.File{Name: name, Write: write}}
}

// Partial returns the result of a run that did part of its work: the
// steps in completed finished and those in incomplete didn't, such as an
// issue emailed to its readers whose post to a partner's feed failed. The
// panel shows it as a warning toast titled "Done in part" that lists both.
func Partial(completed, incomplete []*Step) *Result {
	partial := &bind.Partial{}
	for _, step := range completed {
		partial.Completed = append(partial.Completed, bind.Step{Label: step.label, Reason: step.reason})
	}
	for _, step := range incomplete {
		partial.Incomplete = append(partial.Incomplete, bind.Step{Label: step.label, Reason: step.reason})
	}

	return &Result{partial: partial}
}

// Step is a step of an action's run, which Partial reports as finished or
// not.
type Step struct {
	label, reason i18n.Label
}

// NewStep returns the step labelled label, such as "Emailed the readers".
func NewStep[L i18n.Words](label L) *Step {
	return &Step{label: i18n.LabelOf(label)}
}

// Reason sets why the step didn't finish, which the toast shows beside its
// label.
func (s *Step) Reason[L i18n.Words](reason L) *Step {
	s.reason = i18n.LabelOf(reason)

	return s
}

// Redirect goes to url once the action has run, with an Inertia visit, such
// as the record's edit page.
func (r *Result) Redirect(url string) *Result {
	r.redirect, r.leads = url, bind.LeadsVisit

	return r
}

// RedirectExternal goes to url once the action has run, with a full page
// load, as another site's page needs, such as a payment provider's. A URL
// that isn't relative, nor over the web, mail or the phone, fails the run
// with a 500.
func (r *Result) RedirectExternal(url string) *Result {
	r.redirect, r.leads = url, bind.LeadsExternal

	return r
}

// OpenInNewTab opens the URL that Redirect or RedirectExternal set in a new
// tab instead, while the page that the action ran from stays and shows the
// run's toast.
func (r *Result) OpenInNewTab() *Result {
	if r.redirect != "" {
		r.leads = bind.LeadsNewTab
	}

	return r
}

// Data carries value, the action's application data, such as the time a
// post was published, beside the run's presentation. The panel's toast,
// redirect and download don't show it; what reads a run's outcome rather
// than its words returns it. A value that doesn't encode as JSON fails the
// run with a 500.
func (r *Result) Data(value any) *Result {
	r.data, r.dataErr = nil, nil
	encoded, err := json.Marshal(value)
	if err != nil {
		r.dataErr = err
		return r
	}
	r.data = encoded

	return r
}

// DataValue returns the application data that Data carries, as JSON, nil
// without any, and the error of a value that doesn't encode.
func (r *Result) DataValue() (jsontext.Value, error) {
	if r.dataErr != nil {
		return nil, fmt.Errorf("the action's data doesn't encode as JSON: %w", r.dataErr)
	}

	return r.data, nil
}

// IsPartial reports whether the run did part of its work, as Partial
// returns.
func (r *Result) IsPartial() bool { return r != nil && r.partial != nil }

// Undo offers the record action A on the result toast when the record still permits it.
func (r *Result) Undo[A any]() *Result {
	r.undo = reflect.TypeFor[A]()
	for r.undo.Kind() == reflect.Pointer {
		r.undo = r.undo.Elem()
	}
	return r
}

func (r *Result) bound(ctx context.Context) *bind.Result {
	if r == nil {
		return &bind.Result{}
	}
	notification := r.notification
	if r.notifier != nil {
		notification = new(r.notifier.Toast(ctx))
	}
	return &bind.Result{Notification: notification, Undo: r.undo, Redirect: r.redirect, Leads: r.leads, Download: r.download, Revealed: r.revealed.bound(ctx), Partial: r.partial, Data: r.data, DataErr: r.dataErr}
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

package halogen

import (
	"context"
	"encoding/json/jsontext"
	"log/slog"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/event"
)

// A panel dispatches an event for each write of its resources and for each
// moment of its security, with Laravel's event.Dispatch, which an
// application's listeners receive, such as an audit log's. A write's event
// is dispatched inside the write's database transaction when it has one, so
// that its listeners run once the write commits and never for a write that
// rolled back. A security event is logged too, at the level of its kind,
// with the panel, the user's key or the login typed, and the address, but
// never a password or a record's values. halogentest's AssertWriteEvent and
// AssertSecurityEvent assert them on Laravel's event fake.
//
// Beside them, the panel dispatches Laravel's own events of package auth,
// once for each login, sign-up and reset, so that a listener of the
// application's hears the panel's as it hears the website's. A login attempt
// dispatches auth.AttemptingLogin, then auth.LoggedIn or auth.LoginFailed,
// and one over the throttle auth.LoginThrottled alone. A sign-up dispatches
// auth.Registered, then auth.LoggedIn. An impersonation dispatches none of
// them, since nobody logged in.

var masked = jsontext.Value(`"[redacted]"`)

// FieldChange is the change that a write made to one of its form's fields:
// the column's value before and after, as the record's JSON writes it.
type FieldChange struct {
	Field string
	Old   jsontext.Value
	New   jsontext.Value
}

// RecordCreated is a record that a resource's create page created.
type RecordCreated struct {
	// Panel is the panel's path, such as /admin.
	Panel string
	// Resource is the resource's slug.
	Resource string
	// Key is the record's ID.
	Key any
	// Actor is the ID of the user who wrote it, as auth.ID gives it.
	Actor string
	// Changes is the form's fields that the create wrote, each from null.
	Changes []FieldChange
}

// RecordUpdated is a record that a resource's edit page saved, which
// changed at least one of its form's fields.
type RecordUpdated struct {
	Panel    string
	Resource string
	Key      any
	Actor    string
	// Changes is the form's fields whose values the save changed.
	Changes []FieldChange
}

// RecordDeleted is a record that a resource deleted.
type RecordDeleted struct {
	Changes  []FieldChange
	Panel    string
	Resource string
	Key      any
	Actor    string
}

// Change returns the change of the field, if the write changed it.
func (e RecordCreated) Change(field string) (FieldChange, bool) {
	return changeOf(e.Changes, field)
}

// Change returns the change of the field, if the save changed it.
func (e RecordUpdated) Change(field string) (FieldChange, bool) {
	return changeOf(e.Changes, field)
}

func changeOf(changes []FieldChange, field string) (FieldChange, bool) {
	for _, change := range changes {
		if change.Field == field {
			return change, true
		}
	}

	return FieldChange{}, false
}

// LoginFailed is a login to the panel whose password or login didn't match.
type LoginFailed struct {
	Panel string
	// Login is the login as the form sent it.
	Login string
	IP    string
}

// Lockout is a login to the panel that its throttle refused.
type Lockout struct {
	Panel string
	Login string
	IP    string
}

// LoggedIn is a user who logged in to the panel, or who came back to it with
// a remember cookie after their session ended.
type LoggedIn struct {
	Panel string
	Actor string
	IP    string
	// Remembered is whether a remember cookie logged the user in. It is
	// false for the login that asked for the cookie.
	Remembered bool
}

// LoggedOut is a user who logged out of the panel.
type LoggedOut struct {
	Panel string
	Actor string
}

// AuthorizationDenied is a logged-in user's request that the panel denied:
// a 403 from its access ability, a policy or a field they may not change,
// or a write that its policy denies, which goes back to its page with the
// denial as a toast.
type AuthorizationDenied struct {
	Panel  string
	Actor  string
	Method string
	// Path is the request's path, such as /admin/posts/42, without its
	// query string.
	Path string
}

// ExportDownloaded is a user's download of an export: the file of a
// streamed one, or of a queued one.
type ExportDownloaded struct {
	Panel string
	// Resource is the resource's slug.
	Resource string
	Actor    string
	// File is the name of a queued export's file, such as
	// 01k7xrwx0e4cmfrgz8f5t0xfjn.csv, and empty for a streamed export,
	// which has no file.
	File string
}

// ImportStarted is an import that a user started, which the panel queued.
type ImportStarted struct {
	Panel    string
	Resource string
	Actor    string
	// Rows is how many rows the file holds.
	Rows int
}

// Outside a transaction the write is saved already, so a listener's failure is reported, as db.Transaction reports one
// that comes after its commit. Inside one, only a listener that runs at dispatch fails, and the write with it.
func dispatchWrite(ctx context.Context, e any) error {
	err := event.Dispatch(ctx, e)
	if err == nil || db.InTransaction(ctx) {
		return err
	}
	laravel.Report(ctx, err)

	return nil
}

type securityEvent interface {
	log(ctx context.Context)
}

func (e LoginFailed) log(ctx context.Context) {
	slog.WarnContext(ctx, "Panel login failed", "panel", e.Panel, "login", e.Login, "ip", e.IP)
}

func (e Lockout) log(ctx context.Context) {
	slog.WarnContext(ctx, "Panel login locked out", "panel", e.Panel, "login", e.Login, "ip", e.IP)
}

func (e LoggedIn) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel login", "panel", e.Panel, "actor", e.Actor, "ip", e.IP, "remembered", e.Remembered)
}

func (e LoggedOut) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel logout", "panel", e.Panel, "actor", e.Actor)
}

func (e PasswordResetRequested) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel password reset requested", "panel", e.Panel, "email", e.Email, "ip", e.IP)
}

func (e PasswordReset) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel password reset", "panel", e.Panel, "actor", e.Actor, "ip", e.IP)
}

func (e AuthorizationDenied) log(ctx context.Context) {
	slog.WarnContext(ctx, "Panel authorization denied", "panel", e.Panel, "actor", e.Actor, "method", e.Method, "path", e.Path)
}

func (e ExportDownloaded) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel export downloaded", "panel", e.Panel, "resource", e.Resource, "actor", e.Actor, "file", e.File)
}

func (e ImportStarted) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel import started", "panel", e.Panel, "resource", e.Resource, "actor", e.Actor, "rows", e.Rows)
}

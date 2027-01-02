package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"log/slog"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/log"

	"halogenhq.dev/halogen/internal/accountflows"
	"halogenhq.dev/halogen/schema"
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

// Origin is where a write or a refused request comes from: an AI client
// through the panel's MCP server, a script through its HTTP API, the panel's
// assistant, or a user who acts as the actor. The zero Origin is the actor on
// the panel's own pages. The write events, AuthorizationDenied and
// AIToolCalled carry it, and the activity log shows it, as "Minh Nguyen via
// Claude".
type Origin struct {
	// Kind is what acted as the user, and empty for the user on the panel's
	// own pages.
	Kind schema.ActivityOriginKind `json:"kind"`
	// Client is the client's name: its OAuth registration's, or its personal
	// access token's. The assistant has none.
	Client string `json:"client,omitzero"`
	// Token is the ID of the access token that the request carried, never its
	// secret.
	Token string `json:"token,omitzero"`
	// Conversation is the ID of the assistant's conversation in which the user
	// approved the write.
	Conversation string `json:"conversation,omitzero"`
	// Impersonator is the ID of the user who acted as the actor in an
	// impersonation, as auth.ID gives it.
	Impersonator string `json:"impersonator,omitzero"`
}

// OriginOf returns where ctx's request comes from, or the request that
// dispatched ctx's job or workflow. It is the zero Origin for the panel's own
// pages and outside a request.
func OriginOf(ctx context.Context) Origin {
	origin, _ := log.Hidden[Origin](ctx, accountflows.OriginKey)

	return origin
}

func withOrigin(ctx context.Context, origin Origin) context.Context {
	return log.WithHidden(ctx, accountflows.OriginKey, origin)
}

// FieldChange is the change that a write made to one of its form's fields:
// the column's value before and after, as the record's JSON writes it.
type FieldChange struct {
	Field string
	// Label is the label of what an action changed beyond the form's fields,
	// which the activity log holds after the form's changes, and empty for a
	// field of the form.
	Label string `json:",omitzero"`
	Old   jsontext.Value
	New   jsontext.Value
	// Labels are the titles of the records that the values name, by the path
	// of the field that names each, such as items.product_id, which the
	// activity log keeps for a record that somebody deletes later. An event's
	// changes have none.
	Labels map[string][]schema.SelectOption `json:",omitzero"`
}

// ActionChange is what an action's run changed of its record beyond the
// form's fields, as the action reported it with action.Changed, such as the
// roles that it gave a user in another package's table: its name, its label
// in the run's locale, and its values before and after as JSON. A secret's
// values read [redacted], unless they are null.
type ActionChange struct {
	Name  string
	Label string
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
	// Title is the record's title, or "" when its resource gives none, or one
	// that the record's JSON leaves out.
	Title string
	// Actor is the ID of the user who wrote it, as auth.ID gives it.
	Actor string
	// Origin is where the write comes from.
	Origin Origin
	// Changes is the form's fields that the create wrote, each from null.
	Changes []FieldChange
}

// RecordUpdated is a record that a resource's edit page saved, which
// changed at least one of its form's fields.
type RecordUpdated struct {
	Panel    string
	Resource string
	Key      any
	Title    string
	Actor    string
	Origin   Origin
	// Changes is the form's fields whose values the save changed.
	Changes []FieldChange
}

// RecordDeleted is a record that a resource deleted.
type RecordDeleted struct {
	Changes  []FieldChange
	Panel    string
	Resource string
	Key      any
	Title    string
	Actor    string
	Origin   Origin
}

// FilesNotDeleted is files of a record that a panel deleted which stay on
// their disk, since the disk refused to delete them or the database couldn't
// tell whether another record holds them. The panel dispatches it once the
// delete commits, and reports each error.
type FilesNotDeleted struct {
	// Changes holds the paths of each field, in the items of a list as the
	// record held them.
	Changes  []FieldChange
	Panel    string
	Resource string
	Key      any
	Title    string
	Actor    string
	Origin   Origin
}

// Change returns the change of the field, if the write changed it.
func (e RecordCreated) Change(field string) (FieldChange, bool) {
	return changeOf(e.Changes, field)
}

// Change returns the change of the field, if the save changed it.
func (e RecordUpdated) Change(field string) (FieldChange, bool) {
	return changeOf(e.Changes, field)
}

// PageSaved is the form of a schema page, such as the application's
// settings, that a user saved, which changed at least one of its fields.
type PageSaved struct {
	Panel string
	// Page is the page's path under the panel, such as website/settings.
	Page   string
	Actor  string
	Origin Origin
	// Changes is the form's fields whose values the save changed from what
	// MountFunc gave, each from null on a page without one, as SubmitFunc
	// received them. A password is redacted, as is a list whose items hold
	// one, and the user's current password isn't among them.
	Changes []FieldChange
}

// Change returns the change of the field, if the save changed it.
func (e PageSaved) Change(field string) (FieldChange, bool) {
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

// LoginFailure is why the panel refused a login. The login page never says
// which, so that it tells no one who has an account.
type LoginFailure string

// The values of LoginFailure.
const (
	// LoginFailureCredentials is a wrong password, or a login, a social
	// account or a passkey that no user has.
	LoginFailureCredentials LoginFailure = "credentials"
	// LoginFailurePanelAccess is a user who proved who they are, and whom
	// the panel's access ability denies.
	LoginFailurePanelAccess LoginFailure = "panel_access"
	// LoginFailureLoginPage is the refusal of the login page's own check,
	// which runs before the password's.
	LoginFailureLoginPage LoginFailure = "login_page"
)

// LoginFailed is a login that the panel refused.
type LoginFailed struct {
	Panel string
	// Login is the login as the form sent it, a social account's such as
	// github:1234, or passkey for a login with a passkey, which names none.
	Login  string
	Reason LoginFailure
	IP     string
}

// Lockout is a login to the panel that its throttle refused.
type Lockout struct {
	Panel string
	// Login is the login, as [LoginFailed] names it.
	Login string
	IP    string
}

// SecondFactorChanged is a user who turned one of their second factors on or
// off, or who added or removed a passkey.
type SecondFactorChanged struct {
	Panel string
	Actor string
	// Factor is app, email or passkey.
	Factor string
	// Enabled is whether the user turned it on, or added the passkey.
	Enabled bool
	IP      string
}

// RecoveryCodesRegenerated is a user who replaced the recovery codes of their
// authenticator app, which it never holds. The old codes stopped working.
type RecoveryCodesRegenerated struct {
	Panel string
	Actor string
	IP    string
}

// SecondFactorFailed is an answer to the login's second step that the panel
// refused.
type SecondFactorFailed struct {
	Panel string
	// Actor is the key of the user whose login asked for it.
	Actor string
	// Factor is the ID of the factor, such as app, email or passkey, or
	// recovery_code. It is empty for one that the user hasn't turned on.
	Factor string
	IP     string
	// Repeated is whether the panel refused an answer to the same challenge
	// before. The activity log keeps the first one alone.
	Repeated bool
}

// LoggedIn is a user who logged in to the panel, or who came back to it with
// a remember cookie after their session ended. After a login on a page of
// the application's, or through the panel's Guard, the first page that the
// user opens in one of the application's panels dispatches it, once for the
// session.
type LoggedIn struct {
	Panel string
	Actor string
	IP    string
	// Remembered is whether a remember cookie logged the user in on the
	// panel's own request. It is false for the login that asked for the
	// cookie.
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
	Panel string
	Actor string
	// Origin is where the request comes from.
	Origin Origin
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

// ImportEnd is how an import ended.
type ImportEnd string

// The values of ImportEnd.
const (
	// ImportEndFinished is an import that wrote or refused each of its rows.
	ImportEndFinished ImportEnd = "finished"
	// ImportEndFailed is an import whose run stopped on an error. "Try
	// again" resumes it while its files are kept, and it ends once more.
	ImportEndFailed ImportEnd = "failed"
	// ImportEndCancelled is an import that its user cancelled.
	ImportEndCancelled ImportEnd = "cancelled"
)

// ImportEnded is an import that ended, with the rows that it wrote and
// refused by then.
type ImportEnded struct {
	Panel    string
	Resource string
	// Actor is the key of the user who started it.
	Actor string
	End   ImportEnd
	// Written is how many rows it wrote.
	Written int
	// Refused is how many rows it refused, such as those that fail their
	// validation.
	Refused int
}

// AIToolOutcome is what came of a tool's call.
type AIToolOutcome string

// The values of AIToolOutcome.
const (
	// AIToolOutcomeAnswered is a call that read or wrote, or whose run goes on
	// in the queue.
	AIToolOutcomeAnswered AIToolOutcome = "answered"
	// AIToolOutcomeProposed is a call that waits for the user's yes, and wrote
	// nothing. The call that follows it is an event of its own.
	AIToolOutcomeProposed AIToolOutcome = "proposed"
	// AIToolOutcomeRefused is a call that was refused, such as for a record
	// that the user may not read or a value that isn't valid.
	AIToolOutcomeRefused AIToolOutcome = "refused"
	// AIToolOutcomeFailed is a call that failed on an error of the server,
	// which is reported.
	AIToolOutcomeFailed AIToolOutcome = "failed"
)

// AIToolCalled is a call of one of the panel's tools by an AI client or the
// panel's assistant: what it did and on how many records, never what it sent
// or what it read. A call over the rate limit reaches no tool, so it
// dispatches none.
type AIToolCalled struct {
	Panel string
	// Actor is the key of the user whom the call acted as.
	Actor string
	// Origin is the AI client with its token, or the assistant with its
	// conversation.
	Origin Origin
	// Tenant is the key of the tenant that the call ran under, and empty
	// outside one.
	Tenant string
	// Tool is the tool's wire name, such as list-records.
	Tool string
	// Resource is the slug of the resource that the call named. It is empty for
	// a tool over several, and for a slug that the panel doesn't have.
	Resource string
	// Records is how many records it read or wrote, or asks to write.
	Records int
	Outcome AIToolOutcome
}

// QueuedActionStarted is an action on the queue whose first job began, once
// the panel let its user in again. What its modal took stays out, since it
// may hold a secret.
type QueuedActionStarted struct {
	// Run is the run's ID, a ULID, which its [QueuedActionEnded] and each
	// [BulkActionRan] of it hold too, the latter as its Batch.
	Run string
	// Panel is the panel's path, such as /admin.
	Panel string
	// Tenant is the tenant that the action runs under, as tenancy.ID names
	// it, such as Publication:3, or "".
	Tenant string
	// Resource is the resource's slug, or the path of a relation manager's
	// list, such as orders/7/relations/items. It is empty for an action of a
	// page.
	Resource string
	// Page is the page's path under the panel's, for an action of a page.
	Page   string
	Action string
	// Label is the action's label, in the words of who ran it.
	Label string
	// Actor is the key of the user who ran it.
	Actor string
	// Origin is where the run was asked for.
	Origin Origin
	// Records is how many records it runs on, and 0 for an action on none.
	Records int
}

// QueuedActionEnd is how the run of a queued action ended.
type QueuedActionEnd string

// The values of QueuedActionEnd. A run that failed or was cancelled keeps
// what it wrote.
const (
	QueuedActionEndFinished  QueuedActionEnd = "finished"
	QueuedActionEndFailed    QueuedActionEnd = "failed"
	QueuedActionEndCancelled QueuedActionEnd = "cancelled"
)

// QueuedActionEnded is an action on the queue whose jobs ran, or that its
// user cancelled. It has no [QueuedActionStarted] when none of them began.
// Its fields read as those of that event.
type QueuedActionEnded struct {
	Run      string
	Panel    string
	Tenant   string
	Resource string
	Page     string
	Action   string
	Label    string
	Actor    string
	Origin   Origin
	Records  int
	// Succeeded is how many of Records the action ran on, without those
	// that it skipped or failed on.
	Succeeded int
	End       QueuedActionEnd
}

type writeEvent interface{ from(origin Origin) any }

func (e RecordCreated) from(origin Origin) any     { e.Origin = origin; return e }
func (e RecordUpdated) from(origin Origin) any     { e.Origin = origin; return e }
func (e RecordDeleted) from(origin Origin) any     { e.Origin = origin; return e }
func (e FilesNotDeleted) from(origin Origin) any   { e.Origin = origin; return e }
func (e PageSaved) from(origin Origin) any         { e.Origin = origin; return e }
func (e ActionRan) from(origin Origin) any         { e.Origin = origin; return e }
func (e BulkActionRan) from(origin Origin) any     { e.Origin = origin; return e }
func (e ResourceActionRan) from(origin Origin) any { e.Origin = origin; return e }
func (e PageActionRan) from(origin Origin) any     { e.Origin = origin; return e }
func (e PanelActionRan) from(origin Origin) any    { e.Origin = origin; return e }

// Outside a transaction the write is saved already, so a listener's failure is reported, as db.Transaction reports one
// that comes after its commit. Inside one, only a listener that runs at dispatch fails, and the write with it.
func dispatchWrite(ctx context.Context, e writeEvent) error {
	err := event.Dispatch(ctx, e.from(OriginOf(ctx)))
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
	slog.WarnContext(ctx, "Panel login failed", "panel", e.Panel, "login", e.Login, "reason", e.Reason, "ip", e.IP)
}

func (e SecondFactorChanged) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel second factor changed", "panel", e.Panel, "actor", e.Actor, "factor", e.Factor, "enabled", e.Enabled, "ip", e.IP)
}

func (e RecoveryCodesRegenerated) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel recovery codes regenerated", "panel", e.Panel, "actor", e.Actor, "ip", e.IP)
}

func (e SecondFactorFailed) log(ctx context.Context) {
	slog.WarnContext(ctx, "Panel second factor failed", "panel", e.Panel, "actor", e.Actor, "factor", e.Factor, "ip", e.IP)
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

func (e PasswordChanged) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel password changed", "panel", e.Panel, "actor", e.Actor, "ip", e.IP)
}

func (e LoggedOutForInactivity) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel logout for inactivity", "panel", e.Panel, "actor", e.Actor, "ip", e.IP)
}

func (e LoginExpired) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel login expired", "panel", e.Panel, "actor", e.Actor, "ip", e.IP)
}

func (e OtherDevicesLoggedOut) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel other devices logged out", "panel", e.Panel, "actor", e.Actor, "ip", e.IP)
}

func (e AuthorizationDenied) log(ctx context.Context) {
	attrs := []any{"panel", e.Panel, "actor", e.Actor, "origin", cmp.Or(string(e.Origin.Kind), "panel")}
	if e.Origin.Client != "" {
		attrs = append(attrs, "client", e.Origin.Client)
	}
	if e.Origin.Impersonator != "" {
		attrs = append(attrs, "impersonator", e.Origin.Impersonator)
	}
	slog.WarnContext(ctx, "Panel authorization denied", append(attrs, "method", e.Method, "path", e.Path)...)
}

func (e ExportDownloaded) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel export downloaded", "panel", e.Panel, "resource", e.Resource, "actor", e.Actor, "file", e.File)
}

func (e ImportStarted) log(ctx context.Context) {
	slog.InfoContext(ctx, "Panel import started", "panel", e.Panel, "resource", e.Resource, "actor", e.Actor, "rows", e.Rows)
}

func (e ImportEnded) log(ctx context.Context) {
	level := slog.LevelInfo
	if e.End == ImportEndFailed {
		level = slog.LevelWarn
	}
	slog.Log(ctx, level, "Panel import "+string(e.End), "panel", e.Panel, "resource", e.Resource, "actor", e.Actor, "written", e.Written, "refused", e.Refused)
}

func (e AIToolCalled) log(ctx context.Context) {
	attrs := []any{"panel", e.Panel, "actor", e.Actor}
	if e.Origin.Client != "" {
		attrs = append(attrs, "client", e.Origin.Client, "token", e.Origin.Token)
	}
	if e.Tenant != "" {
		attrs = append(attrs, "tenant", e.Tenant)
	}
	if e.Resource != "" {
		attrs = append(attrs, "resource", e.Resource)
	}
	slog.InfoContext(ctx, "Panel AI tool called", append(attrs, "tool", e.Tool, "records", e.Records, "outcome", e.Outcome)...)
}

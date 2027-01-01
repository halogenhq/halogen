package halogen

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"fmt"
	"slices"
	"strings"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/tenancy"
)

// A loggedRun names the entry of a record event after the action that wrote the record, with the batch that the records of
// one run share.
type loggedRun struct {
	event, batch string
}

type loggedRunKey struct{}

func loggedRunOf(ctx context.Context) loggedRun {
	run, _ := ctx.Value(loggedRunKey{}).(loggedRun)

	return run
}

func loggedAs(ctx context.Context, event, batch string) context.Context {
	return context.WithValue(ctx, loggedRunKey{}, loggedRun{event, cmp.Or(batch, loggedRunOf(ctx).batch)})
}

type unloggedKey struct{}

// unlogged keeps the record events that are dispatched on ctx out of the log.
func unlogged(ctx context.Context) context.Context {
	return context.WithValue(ctx, unloggedKey{}, true)
}

// The name in the log of the resource whose events name it by path, which for a nested one holds its parent record's key.
type loggedResource struct {
	path, name string
}

type loggedResourceKey struct{}

// logged gives the events that the resource dispatches on ctx its name in the log.
func (r *resource) logged(ctx context.Context) context.Context {
	if r == nil {
		return ctx
	}

	return context.WithValue(ctx, loggedResourceKey{}, loggedResource{r.listPath(), r.logName()})
}

func loggedNameOf(ctx context.Context, path string) string {
	if logged, ok := ctx.Value(loggedResourceKey{}).(loggedResource); ok && logged.path == path {
		return logged.name
	}

	return path
}

// logName is the slug, under the parent's for a nested resource, as meetups/agenda-items, which no other resource of
// the panel has.
func (r *resource) logName() string {
	r = cmp.Or(r.activitySource, r)
	parent := r.parent()
	if parent == nil {
		return r.labels.Slug
	}

	return parent.labels.Slug + "/" + cmp.Or(r.nested.slug, r.labels.Slug)
}

// lastParts are the names of the panel's other lists without the path before them, as agenda-items, which the entries of
// earlier releases kept.
func (p *panel) lastParts() map[string]bool {
	parts := map[string]bool{}
	for _, resource := range p.resources {
		if path := resource.logName(); strings.Contains(path, "/") {
			parts[path[strings.LastIndexByte(path, '/')+1:]] = true
		}
		for _, lens := range resource.lenses {
			parts[lens.name] = true
		}
	}

	return parts
}

// An entry of an earlier release has no title, and one whose name another list may have had tells of neither.
func (p *panel) isUncertain(entry storedActivity) bool {
	return !entry.titled && p.activity.lastParts[entry.Resource]
}

// The record event of these built-ins is their entry.
func logsItsWrite(action string) bool {
	switch bind.Builtin(action) {
	case bind.BuiltinDelete, bind.BuiltinRestore, bind.BuiltinForceDelete:
		return true
	}

	return false
}

// The writes are heard at dispatch, so that a write that rolls back takes its entry with it, and the security events,
// which have no record, after the commit.
func (p *panel) listenForActivity(app *laravel.Registrar) {
	if p.activity.log == nil {
		return
	}
	p.activity.lastParts = p.lastParts()
	unlogged, logged := map[string]bool{}, map[string]*resource{}
	for _, resource := range p.resources {
		if name := resource.logName(); resource.hasActivityLog() {
			logged[name] = resource
		} else {
			unlogged[name] = true
		}
	}
	for _, page := range p.pages {
		unlogged[page.path()] = page.unlogged
	}
	record := func(ctx context.Context, activity Activity) error {
		// Another panel may answer at the same path on another host.
		if activity.Panel != p.path || ctx.Value(panelKey{}) != p || unlogged[activity.Resource] || activity.Actor == "" && activity.RecordKey == "" {
			return nil
		}

		return p.recordActivity(ctx, activity)
	}
	write := func(ctx context.Context, panel, slug, actor, event string, key any, title, batch string, changes []FieldChange) error {
		if ctx.Value(unloggedKey{}) != nil {
			return nil
		}
		name := loggedNameOf(ctx, slug)
		if resource, ok := logged[name]; ok && panel == p.path && ctx.Value(panelKey{}) == p {
			var err error
			if changes, err = resource.loggedChanges(ctx, changes); err != nil {
				return err
			}
		}
		activity := Activity{Actor: actor, Panel: panel, Resource: name, RecordTitle: strings.TrimSpace(title), Event: event, Batch: batch, Changes: changes}
		if key != nil {
			activity.RecordKey = fmt.Sprint(key)
		}
		if from, ok := restoredFrom(ctx, activity); ok {
			activity.Event, activity.RestoredFrom = valuesRestored, from
		}

		return record(ctx, activity)
	}
	ran := func(ctx context.Context, panel, place, actor, action string) error {
		return record(ctx, Activity{Actor: actor, Panel: panel, Resource: place, Event: action})
	}
	security := func(ctx context.Context, panel, slug, actor, event string, details ...FieldChange) error {
		return record(ctx, Activity{Actor: actor, Panel: panel, Resource: loggedNameOf(ctx, slug), Event: event, Changes: details})
	}
	app.Listeners(
		laravel.ListenAtDispatch(func(ctx context.Context, e RecordCreated) error {
			return write(ctx, e.Panel, e.Resource, e.Actor, "created", e.Key, e.Title, "", e.Changes)
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e RecordUpdated) error {
			run := loggedRunOf(ctx)
			if run.event == "" {
				run = loggedRun{event: "updated"}
			}
			return write(ctx, e.Panel, e.Resource, e.Actor, run.event, e.Key, e.Title, run.batch, e.Changes)
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e RecordDeleted) error {
			run := loggedRunOf(ctx)
			event := cmp.Or(run.event, "deleted")
			if run.event == "" && run.batch != "" {
				event = string(bind.BuiltinDelete)
			}
			return write(ctx, e.Panel, e.Resource, e.Actor, event, e.Key, e.Title, run.batch, e.Changes)
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e FilesNotDeleted) error {
			return write(ctx, e.Panel, e.Resource, e.Actor, filesNotDeleted, e.Key, e.Title, "", e.Changes)
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e PageSaved) error {
			return record(ctx, Activity{Actor: e.Actor, Panel: e.Panel, Resource: e.Page, Event: pageSaved, Changes: e.Changes})
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e ActionRan) error {
			if logsItsWrite(e.Action) {
				return nil
			}
			return write(ctx, e.Panel, e.Resource, e.Actor, e.Action, e.Key, e.Title, "", withActionChanges(e.Changes, e.ActionChanges))
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e BulkActionRan) error {
			if logsItsWrite(e.Action) {
				return nil
			}
			return write(ctx, e.Panel, e.Resource, e.Actor, e.Action, e.Key, e.Title, e.Batch, withActionChanges(e.Changes, e.ActionChanges))
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e ResourceActionRan) error {
			return ran(ctx, e.Panel, loggedNameOf(ctx, e.Resource), e.Actor, e.Action)
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e PageActionRan) error {
			return ran(ctx, e.Panel, e.Page, e.Actor, e.Action)
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e PanelActionRan) error {
			return ran(ctx, e.Panel, "", e.Actor, e.Action)
		}),
		laravel.Listen(func(ctx context.Context, e LoggedIn) error {
			return security(ctx, e.Panel, "", e.Actor, "logged_in", detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e LoggedOut) error {
			return security(ctx, e.Panel, "", e.Actor, "logged_out")
		}),
		laravel.Listen(func(ctx context.Context, e LoggedOutForInactivity) error {
			return security(ctx, e.Panel, "", e.Actor, "logged_out_for_inactivity", detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e LoginExpired) error {
			return security(ctx, e.Panel, "", e.Actor, "login_expired", detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e PasswordReset) error {
			return security(ctx, e.Panel, "", e.Actor, "password_reset", detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e PasswordChanged) error {
			return security(ctx, e.Panel, "", e.Actor, "password_changed", detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e OtherDevicesLoggedOut) error {
			return security(ctx, e.Panel, "", e.Actor, "other_devices_logged_out", detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e SecondFactorFailed) error {
			if e.Repeated {
				return nil
			}

			return security(ctx, e.Panel, "", e.Actor, "second_factor_failed", present(detail("factor", e.Factor), detail("ip", e.IP))...)
		}),
		laravel.Listen(func(ctx context.Context, e SecondFactorChanged) error {
			if e.Factor == passkeyFactor {
				return security(ctx, e.Panel, "", e.Actor, turned(e.Enabled, "passkey_added", "passkey_removed"), detail("ip", e.IP))
			}

			return security(ctx, e.Panel, "", e.Actor, turned(e.Enabled, "second_factor_enabled", "second_factor_disabled"), detail("factor", e.Factor), detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e RecoveryCodesRegenerated) error {
			return security(ctx, e.Panel, "", e.Actor, "recovery_codes_regenerated", detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e accounts.EmailChangeRequested) error {
			return security(ctx, e.Panel, "", e.Actor, "email_change_requested", detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e accounts.EmailChanged) error {
			return security(ctx, e.Panel, "", e.Actor, "email_changed", detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e accounts.EmailChangeReverted) error {
			return security(ctx, e.Panel, "", e.Actor, "email_change_reverted", detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e accounts.ImpersonationStarted) error {
			return security(ctx, e.Panel, "", e.Actor, "impersonation_started", detail("account", e.Impersonated), detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e accounts.ImpersonationStopped) error {
			// The request began as the other user's.
			return security(withOrigin(ctx, Origin{}), e.Panel, "", e.Actor, "impersonation_stopped", detail("account", e.Impersonated), detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e ai.AccessTokenCreated) error {
			return security(ctx, e.Panel, "", e.Actor, "access_token_created", present(detail("token", e.Name), detail("scopes", e.Grant.String()), detail("ip", e.IP))...)
		}),
		laravel.Listen(func(ctx context.Context, e ai.AccessTokenRevoked) error {
			return security(ctx, e.Panel, "", e.Actor, "access_token_revoked", present(detail("token", e.Name), detail("account", another(e.Actor, e.User)), detail("ip", e.IP))...)
		}),
		laravel.Listen(func(ctx context.Context, e ai.ClientAuthorized) error {
			return security(ctx, e.Panel, "", e.Actor, "ai_client_authorized", present(detail("client", e.Name), detail("client_id", e.Client), detail("scopes", e.Grant.String()), detail("issuer", e.Issuer), detail("ip", e.IP))...)
		}),
		laravel.Listen(func(ctx context.Context, e ai.ClientRevoked) error {
			return security(ctx, e.Panel, "", e.Actor, "ai_client_revoked", present(detail("client", e.Name), detail("client_id", e.Client), detail("account", another(e.Actor, e.User)), detail("ip", e.IP))...)
		}),
		laravel.Listen(func(ctx context.Context, e ai.ScopeElevated) error {
			return security(ctx, e.Panel, "", e.Actor, "ai_scope_elevated", present(detail("client", e.Name), detail("client_id", e.Client), detail("scopes", e.Added.String()), detail("ip", e.IP))...)
		}),
		// In the deletion's transaction, while the user's row is still there for the entry's key to point to.
		laravel.ListenAtDispatch(func(ctx context.Context, e accounts.AccountDeleted) error {
			return security(ctx, e.Panel, "", e.Actor, "account_deleted", detail("account", e.Actor), detail("ip", e.IP))
		}),
		laravel.Listen(func(ctx context.Context, e AuthorizationDenied) error {
			return security(ctx, e.Panel, "", e.Actor, "authorization_denied", detail("method", e.Method), detail("path", e.Path))
		}),
		laravel.Listen(func(ctx context.Context, e ExportDownloaded) error {
			return security(ctx, e.Panel, e.Resource, e.Actor, "export_downloaded", detail("file", e.File))
		}),
		laravel.Listen(func(ctx context.Context, e ImportStarted) error {
			return security(ctx, e.Panel, e.Resource, e.Actor, "import_started", detail("rows", e.Rows))
		}),
		laravel.Listen(func(ctx context.Context, e ImportEnded) error {
			return security(ctx, e.Panel, e.Resource, e.Actor, "import_"+string(e.End), detail("written", e.Written), detail("refused", e.Refused))
		}),
	)
}

func (p *panel) recordActivity(ctx context.Context, activity Activity) error {
	activity.Panel, activity.Origin = p.rowsPath(), OriginOf(ctx)
	if tenant, ok := tenancy.Key[any](ctx); ok {
		activity.Tenant = fmt.Sprint(tenant)
	}

	return p.activity.log.Record(ctx, activity)
}

func turned(on bool, enabled, disabled string) string {
	if on {
		return enabled
	}

	return disabled
}

// Only an administrator acts on an account that isn't theirs.
func another(actor, user string) string {
	if actor == user {
		return ""
	}

	return user
}

func present(details ...FieldChange) []FieldChange {
	return slices.DeleteFunc(details, func(d FieldChange) bool { return string(d.New) == `""` })
}

// An action's own changes follow the form's, each under its label. The other listeners share the event's list, which
// stays as it is.
func withActionChanges(changes []FieldChange, reported []ActionChange) []FieldChange {
	changes = slices.Clip(changes)
	for _, change := range reported {
		changes = append(changes, FieldChange{Field: change.Name, Label: change.Label, Old: change.Old, New: change.New})
	}

	return changes
}

func detail(name string, v any) FieldChange {
	value, _ := json.Marshal(v)

	return FieldChange{Field: name, Old: []byte("null"), New: value}
}

// Package activitylog records a panel's writes and security events, and
// presents their history as record timelines and a filterable Activity page.
package activitylog

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/tenancy"
)

// Log keeps the history of panels whose users are U.
type Log[U auth.Authenticatable] struct{ table string }

// New returns a log backed by the application's activity table.
func New[U auth.Authenticatable](table string) *Log[U] { return &Log[U]{table: table} }

// Entry is a stored event. Keys are text regardless of the model's key type.
type Entry struct {
	ID     string
	UserID *string
	Panel  string
	// Resource is the slug of the record's resource, or the path of the page
	// whose form was saved, which has no RecordKey.
	Resource  *string
	RecordKey *string
	Event     string
	Batch     *string
	Tenant    *string
	// Origin is where the event comes from, and nil for the panel's own pages.
	Origin    *db.JSON[halogen.Origin]
	Changes   db.JSON[[]halogen.FieldChange]
	CreatedAt time.Time
}

// Record writes an entry in the current transaction, including an entry
// from a job that has no resource write event of its own. An entry without an
// Origin takes that of ctx's request, or of the request that dispatched the
// job.
func (l *Log[U]) Record(ctx context.Context, e Entry) error {
	if origin := halogen.OriginOf(ctx); e.Origin == nil && origin != (halogen.Origin{}) {
		e.Origin = new(db.NewJSON(origin))
	}
	return db.Table(l.table).Insert(ctx, db.Values{
		"id": str.ULID(), "user_id": e.UserID, "panel": e.Panel, "resource": e.Resource, "record_key": e.RecordKey,
		"event": e.Event, "tenant": e.Tenant, "origin": e.Origin, "batch": e.Batch, "changes": e.Changes,
		"created_at": date.Now(ctx).UTC().Truncate(db.From(ctx).TimePrecision()),
	})
}

// HasTable reports whether the application migrated the log's table.
func (l *Log[U]) HasTable(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasTable(ctx, l.table)
}

// Prune deletes just the named panel's entries older than before.
func (l *Log[U]) Prune(ctx context.Context, panel string, before time.Time) error {
	_, err := db.Table(l.table).WhereEq("panel", panel).WhereLt("created_at", before).Delete(ctx)
	return err
}

// Entries reads a record's stored history, newest first, before the viewer's
// policy narrows the fields. It is for the application's audit and tests.
func (l *Log[U]) Entries(ctx context.Context, panel, resource string, key any) ([]Entry, error) {
	return l.record(panel, resource, fmt.Sprint(key)).Get[Entry](ctx)
}

func (l *Log[U]) record(panel, resource, key string) *db.Query {
	return db.Table(l.table).WhereEq("panel", panel).WhereEq("resource", names.RegisteredSlug(resource)).WhereEq("record_key", key).OrderByDesc("id")
}

func tenant(ctx context.Context) *string {
	if id, ok := tenancy.Key[any](ctx); ok {
		return new(fmt.Sprint(id))
	}
	return nil
}

func detail(name string, v any) halogen.FieldChange {
	value, _ := json.Marshal(v)
	return halogen.FieldChange{Field: name, Old: []byte("null"), New: value}
}

// Listen registers writes at dispatch so a failed write also rolls back its
// history. Security events have no record and run after commit.
func (l *Log[U]) Listen(app *laravel.Registrar, p halogen.ActivityPanel[U]) {
	unlogged := map[string]bool{}
	for _, page := range p.Pages {
		unlogged[page.Path] = !page.Logged
	}
	excluded := map[string]bool{}
	for _, resource := range p.Resources {
		if !resource.Logged {
			excluded[resource.Labels.Slug] = true
		}
	}
	save := func(ctx context.Context, panel, slug, actor, event string, key any, batch *string, changes []halogen.FieldChange) error {
		slug = names.RegisteredSlug(slug)
		if panel != p.Path || !p.IsCurrent(ctx) || excluded[slug] || actor == "" && key == nil {
			return nil
		}
		e := Entry{Panel: panel, Event: event, Batch: batch, Tenant: tenant(ctx), Changes: db.NewJSON(changes)}
		if key != nil {
			e.RecordKey = new(fmt.Sprint(key))
		}
		if actor != "" {
			e.UserID = &actor
		}
		if slug != "" {
			e.Resource = &slug
		}
		return l.Record(ctx, e)
	}
	app.Listeners(
		laravel.ListenAtDispatch(func(ctx context.Context, e halogen.RecordCreated) error {
			return save(ctx, e.Panel, e.Resource, e.Actor, "created", e.Key, nil, e.Changes)
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e halogen.RecordUpdated) error {
			return save(ctx, e.Panel, e.Resource, e.Actor, "updated", e.Key, nil, e.Changes)
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e halogen.RecordDeleted) error {
			return save(ctx, e.Panel, e.Resource, e.Actor, "deleted", e.Key, nil, e.Changes)
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e halogen.PageSaved) error {
			if e.Panel != p.Path || !p.IsCurrent(ctx) || unlogged[e.Page] {
				return nil
			}
			return l.Record(ctx, Entry{UserID: &e.Actor, Panel: e.Panel, Resource: &e.Page, Event: pageSaved, Tenant: tenant(ctx), Changes: db.NewJSON(e.Changes)})
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e halogen.ActionRan) error {
			return save(ctx, e.Panel, e.Resource, e.Actor, e.Action, e.Key, nil, e.Changes)
		}),
		laravel.ListenAtDispatch(func(ctx context.Context, e halogen.BulkActionRan) error {
			return save(ctx, e.Panel, e.Resource, e.Actor, e.Action, e.Key, &e.Batch, e.Changes)
		}),
		laravel.Listen(func(ctx context.Context, e halogen.LoggedIn) error {
			return save(ctx, e.Panel, "", e.Actor, "logged_in", nil, nil, []halogen.FieldChange{detail("ip", e.IP)})
		}),
		laravel.Listen(func(ctx context.Context, e halogen.LoggedOut) error {
			return save(ctx, e.Panel, "", e.Actor, "logged_out", nil, nil, nil)
		}),
		laravel.Listen(func(ctx context.Context, e halogen.PasswordReset) error {
			return save(ctx, e.Panel, "", e.Actor, "password_reset", nil, nil, []halogen.FieldChange{detail("ip", e.IP)})
		}),
		laravel.Listen(func(ctx context.Context, e halogen.AuthorizationDenied) error {
			return save(ctx, e.Panel, "", e.Actor, "authorization_denied", nil, nil, []halogen.FieldChange{detail("method", e.Method), detail("path", e.Path)})
		}),
		laravel.Listen(func(ctx context.Context, e halogen.ExportDownloaded) error {
			return save(ctx, e.Panel, e.Resource, e.Actor, "export_downloaded", nil, nil, []halogen.FieldChange{detail("file", e.File)})
		}),
		laravel.Listen(func(ctx context.Context, e halogen.ImportStarted) error {
			return save(ctx, e.Panel, e.Resource, e.Actor, "import_started", nil, nil, []halogen.FieldChange{detail("rows", e.Rows)})
		}),
		laravel.Listen(func(ctx context.Context, e halogen.ImportEnded) error {
			return save(ctx, e.Panel, e.Resource, e.Actor, "import_"+string(e.End), nil, nil, []halogen.FieldChange{detail("written", e.Written), detail("refused", e.Refused)})
		}),
	)
}

// Package activitylog keeps a panel's activity log in a table of the
// application's database: who wrote, ran or downloaded what, when and from
// where, which the panel shows on its records' timelines and on its Activity
// page.
package activitylog

import (
	"context"
	"reflect"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/pagination"
	"go.laravel.com/str"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/dialect"
	"halogenhq.dev/halogen/internal/optional"
)

// Log keeps the history of the panels whose users are U.
type Log[U auth.Authenticatable] struct{ table string }

// New returns the log kept in table, which a panel takes with ActivityLog.
func New[U auth.Authenticatable](table string) *Log[U] { return &Log[U]{table: table} }

// Keys are text whatever the model's key type, and the origin is null for the panel's own pages.
type row struct {
	ID           string
	UserID       *string
	Panel        string
	Resource     *string
	RecordKey    *string
	RecordTitle  *string
	Event        string
	Batch        *string
	Tenant       *string
	Origin       *db.JSON[halogen.Origin]
	Changes      db.JSON[[]halogen.FieldChange]
	RestoredFrom *string
	CreatedAt    time.Time
}

// Record writes activity in the transaction on ctx, if one is open. An
// application's own code calls it for what no event of the panel tells, such
// as a job's work. An activity without an Origin takes that of ctx's request,
// or of the request that dispatched the job.
func (l *Log[U]) Record(ctx context.Context, activity halogen.Activity) error {
	var origin *db.JSON[halogen.Origin]
	if activity.Origin == (halogen.Origin{}) {
		activity.Origin = halogen.OriginOf(ctx)
	}
	if activity.Origin != (halogen.Origin{}) {
		origin = new(db.NewJSON(activity.Origin))
	}

	return db.Table(l.table).Insert(ctx, db.Values{
		"id": str.ULID(), "user_id": optional.Of(activity.Actor), "panel": activity.Panel, "resource": optional.Of(activity.Resource),
		"record_key": optional.Of(activity.RecordKey), "record_title": activity.RecordTitle, "event": activity.Event, "tenant": optional.Of(activity.Tenant), "origin": origin,
		"batch": optional.Of(activity.Batch), "changes": db.NewJSON(activity.Changes), "restored_from": optional.Of(activity.RestoredFrom),
		"created_at": dialect.Now(ctx),
	})
}

// Timeline returns the entries of record on page, newest first.
func (l *Log[U]) Timeline(ctx context.Context, record halogen.ActivityRecord, page pagination.Page) (*pagination.CursorPaginator[halogen.StoredActivity[U]], error) {
	rows, err := db.Table(l.table).WhereEq("panel", record.Panel).WhereEq("resource", record.Resource).WhereEq("record_key", record.Key).
		OrderByDesc("id").CursorPaginate[row](ctx, page)
	if err != nil {
		return nil, err
	}
	stored, err := l.stored(ctx, rows.Items())
	if err != nil {
		return nil, err
	}

	return rows.Map(stored), nil
}

// List returns up to query.Limit of the entries that query keeps, newest
// first.
func (l *Log[U]) List(ctx context.Context, query halogen.ActivityQuery) ([]halogen.StoredActivity[U], error) {
	q := db.Table(l.table).WhereEq("panel", query.Panel)
	switch {
	case query.WithoutRecord:
		q = q.WhereGroup(func(q *db.Query) *db.Query {
			return q.WhereNull("resource").OrWhereGroup(func(q *db.Query) *db.Query { return q.WhereIn("resource", query.Resources) })
		})
	default:
		q = q.WhereIn("resource", query.Resources)
	}
	if query.Tenant != "" {
		q = q.WhereGroup(func(q *db.Query) *db.Query {
			return q.WhereEq("tenant", query.Tenant).OrWhereGroup(func(q *db.Query) *db.Query { return q.WhereNull("tenant") }).
				OrWhereGroup(func(q *db.Query) *db.Query { return q.WhereIn("resource", query.SharedResources) })
		})
	}
	if len(query.Actors) > 0 {
		q = q.WhereIn("user_id", query.Actors)
	}
	if len(query.Events) > 0 {
		q = q.WhereIn("event", query.Events)
	}
	if len(query.WithoutEvents) > 0 {
		q = q.WhereNotIn("event", query.WithoutEvents)
	}
	if query.RecordKey != "" {
		q = q.WhereEq("record_key", query.RecordKey)
	}
	if query.Search != "" {
		q = q.WhereGroup(func(q *db.Query) *db.Query {
			return q.WhereEq("record_key", query.Search).OrWhereGroup(func(q *db.Query) *db.Query { return q.WhereContains("record_title", query.Search) })
		})
	}
	if !query.From.IsZero() {
		q = q.WhereGe("created_at", query.From)
	}
	if !query.Until.IsZero() {
		q = q.WhereLe("created_at", query.Until)
	}
	if query.Before != "" {
		q = q.WhereLt("id", query.Before)
	}
	rows, err := q.OrderByDesc("id").Limit(query.Limit).Get[row](ctx)
	if err != nil {
		return nil, err
	}

	return l.storedAll(ctx, rows)
}

// Find returns the entries of the panel at panel whose IDs ids hold, as a
// timeline reads the entries that its restores put back.
func (l *Log[U]) Find(ctx context.Context, panel string, ids []string) ([]halogen.StoredActivity[U], error) {
	if len(ids) == 0 {
		return nil, nil
	}
	rows, err := db.Table(l.table).WhereEq("panel", panel).WhereIn("id", ids).Get[row](ctx)
	if err != nil {
		return nil, err
	}

	return l.storedAll(ctx, rows)
}

// Actors returns the users who have an entry in the log of the panel at
// panel.
func (l *Log[U]) Actors(ctx context.Context, panel string) ([]U, error) {
	return l.users(ctx, db.Table(l.table).WhereEq("panel", panel).Select("user_id"))
}

// Prune deletes the entries of the panel at panel written before before, and
// returns how many it deleted.
func (l *Log[U]) Prune(ctx context.Context, panel string, before time.Time) (int64, error) {
	return db.Table(l.table).WhereEq("panel", panel).WhereLt("created_at", before).Delete(ctx)
}

// ForgetUser clears user from the entries of what they did, which stay, and
// returns how many.
func (l *Log[U]) ForgetUser(ctx context.Context, user string) (int64, error) {
	return db.Table(l.table).WhereEq("user_id", user).Update(ctx, db.Values{"user_id": nil})
}

// HasTable reports whether the application migrated the log's table.
func (l *Log[U]) HasTable(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasTable(ctx, l.table)
}

// HasRecordTitle reports whether the log's table has the record_title column.
func (l *Log[U]) HasRecordTitle(ctx context.Context) (bool, error) {
	return db.From(ctx).Schema().HasColumn(ctx, l.table, "record_title")
}

// One query for the users of rows and one for the sizes of their batches, which count the entries that rows don't hold too.
func (l *Log[U]) stored(ctx context.Context, rows []row) (func(row) halogen.StoredActivity[U], error) {
	var keys, batches []string
	for _, entry := range rows {
		for _, key := range []string{optional.Value(entry.UserID), impersonatorOf(entry)} {
			if key != "" && !slices.Contains(keys, key) {
				keys = append(keys, key)
			}
		}
		if entry.Batch != nil && !slices.Contains(batches, *entry.Batch) {
			batches = append(batches, *entry.Batch)
		}
	}
	users := map[string]*U{}
	if len(keys) > 0 {
		found, err := l.users(ctx, keys)
		if err != nil {
			return nil, err
		}
		for i := range found {
			users[found[i].AuthIdentifier()] = &found[i]
		}
	}
	sizes, err := l.batchSizes(ctx, batches)
	if err != nil {
		return nil, err
	}

	return func(entry row) halogen.StoredActivity[U] {
		activity := halogen.Activity{
			Actor: optional.Value(entry.UserID), Panel: entry.Panel, Resource: optional.Value(entry.Resource), RecordKey: optional.Value(entry.RecordKey),
			RecordTitle: optional.Value(entry.RecordTitle), Event: entry.Event, Batch: optional.Value(entry.Batch), Tenant: optional.Value(entry.Tenant), Changes: entry.Changes.V,
			RestoredFrom: optional.Value(entry.RestoredFrom),
		}
		if entry.Origin != nil {
			activity.Origin = entry.Origin.V
		}

		return halogen.StoredActivity[U]{Activity: activity, ID: entry.ID, User: users[activity.Actor], Impersonator: users[impersonatorOf(entry)], BatchSize: sizes[activity.Batch], CreatedAt: entry.CreatedAt, Titled: entry.RecordTitle != nil}
	}, nil
}

func impersonatorOf(entry row) string {
	if entry.Origin == nil {
		return ""
	}

	return entry.Origin.V.Impersonator
}

func (l *Log[U]) storedAll(ctx context.Context, rows []row) ([]halogen.StoredActivity[U], error) {
	stored, err := l.stored(ctx, rows)
	if err != nil {
		return nil, err
	}
	entries := make([]halogen.StoredActivity[U], len(rows))
	for i, entry := range rows {
		entries[i] = stored(entry)
	}

	return entries, nil
}

func (l *Log[U]) users(ctx context.Context, keys any) ([]U, error) {
	column, err := bind.KeyColumn(reflect.TypeFor[U]())
	if err != nil {
		return nil, err
	}

	return model.Query[U]().WhereIn(column, keys).Get(ctx)
}

func (l *Log[U]) batchSizes(ctx context.Context, batches []string) (map[string]int64, error) {
	if len(batches) == 0 {
		return nil, nil
	}
	type total struct {
		Batch   string
		Counted int64
	}
	counts, err := db.Table(l.table).WhereIn("batch", batches).SelectRaw("batch, count(*) as counted").GroupBy("batch").Get[total](ctx)
	if err != nil {
		return nil, err
	}
	sizes := make(map[string]int64, len(counts))
	for _, count := range counts {
		sizes[count.Batch] = count.Counted
	}

	return sizes, nil
}

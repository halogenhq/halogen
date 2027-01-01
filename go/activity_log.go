package halogen

import (
	"context"
	"errors"
	"fmt"
	"net/url"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/inertia"
	"go.laravel.com/pagination"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/doctor"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// ActivityLogStore is the table of the panel's history, which package activitylog
// implements over the application's database. It keeps and reads rows: the
// panel writes an entry for each of its events, and narrows what a reader
// sees to the records and the fields that they may see.
//
// An application may implement one of its own. Halogen adds no method to it:
// what a later release asks of a store is an interface of its own, which a
// store may implement too.
type ActivityLogStore[U auth.Authenticatable] interface {
	// Record writes activity, in the transaction on ctx, if one is open, so
	// that the entry of a write that rolls back goes with it.
	Record(ctx context.Context, activity Activity) error
	// Timeline returns the entries of record on page, newest first, with
	// their cursors.
	Timeline(ctx context.Context, record ActivityRecord, page pagination.Page) (*pagination.CursorPaginator[StoredActivity[U]], error)
	// List returns up to query.Limit of the entries that query keeps, newest
	// first.
	List(ctx context.Context, query ActivityQuery) ([]StoredActivity[U], error)
	// Find returns the entries of the panel at panel whose IDs ids hold, in
	// any order, and leaves out an ID that names none.
	Find(ctx context.Context, panel string, ids []string) ([]StoredActivity[U], error)
	// Actors returns the users who have an entry in the log of the panel at
	// panel, whom the Activity page filters by.
	Actors(ctx context.Context, panel string) ([]U, error)
	// Prune deletes the entries of the panel at panel written before before,
	// and returns how many it deleted.
	Prune(ctx context.Context, panel string, before time.Time) (int64, error)
	// HasTable reports whether the database has the store's table.
	HasTable(ctx context.Context) (bool, error)
	// HasRecordTitle reports whether the store's table holds the titles of the
	// entries' records.
	HasRecordTitle(ctx context.Context) (bool, error)
}

// Activity is an entry to write: who did what to which record of which
// panel, and through what.
type Activity struct {
	// Actor is the key of the user who did it, or "" without one.
	Actor string
	// Origin is where it comes from, the zero Origin for the actor on the
	// panel's own pages.
	Origin Origin
	// Panel is the panel's path, such as /admin.
	Panel string
	// Resource is the slug of the record's resource, under its parent's for a
	// nested one, as meetups/agenda-items, or the path of the page whose form
	// was saved, or "" for what concerns neither, such as a login.
	Resource string
	// RecordKey is the record's primary key as text, or "" without a record.
	RecordKey string
	// RecordTitle is the record's title as the resource gave it when the entry
	// was written, or "" without one.
	RecordTitle string
	// Event is created, updated or deleted, an action's name, page_saved, or
	// a security event's name.
	Event string
	// Batch is the bulk run that the entry belongs to, which the entries of
	// its other records share, or "".
	Batch string
	// Tenant is the key of the tenant that the write ran under as text, or ""
	// without one. The Activity page shows the entries of a record that is
	// gone under that tenant alone.
	Tenant string
	// Changes are the fields that the write changed, as its event carries
	// them.
	Changes []FieldChange
	// RestoredFrom is the ID of the entry whose earlier values a
	// values_restored entry put back, or "".
	RestoredFrom string
}

// StoredActivity is an entry as the store reads it.
type StoredActivity[U any] struct {
	Activity
	// ID is the entry's ULID.
	ID string
	// User is the user whose key Actor is, nil once their account is gone.
	User *U
	// Impersonator is the user whose key the Origin's Impersonator is, nil
	// outside an impersonation and once their account is gone.
	Impersonator *U
	// BatchSize is how many entries the bulk run of the entry wrote, or 0
	// outside one.
	BatchSize int64
	// CreatedAt is when the entry was written.
	CreatedAt time.Time
	// Titled is whether the entry was written with a RecordTitle, even an
	// empty one, which the entries of the releases before 0.8 lack.
	Titled bool
}

// ActivityRecord is the record whose timeline a View page shows.
type ActivityRecord struct {
	// Panel is the panel's path.
	Panel string
	// Resource is the slug of the record's resource, as Activity names it.
	Resource string
	// Key is the record's primary key as text.
	Key string
}

// ActivityQuery is what the Activity page reads: the entries of a panel,
// filtered, newest first, before an entry.
type ActivityQuery struct {
	// Panel is the panel's path.
	Panel string
	// Resources are the slugs of the resources and the paths of the pages
	// whose entries the query keeps.
	Resources []string
	// WithoutRecord is whether the query keeps the entries that concern no
	// resource and no page, such as a login's.
	WithoutRecord bool
	// Tenant is the key of the tenant whose entries the query keeps, as text,
	// with those that no tenant wrote and those of SharedResources, or "" for
	// any tenant's.
	Tenant string
	// SharedResources are the slugs of the resources whose records more than
	// one tenant may reach: the query keeps their entries whatever Tenant is.
	SharedResources []string
	// Actors are the keys of the users whose entries the query keeps, any
	// user's when empty.
	Actors []string
	// Events are the events that the query keeps, any when empty.
	Events []string
	// WithoutEvents are the events that the query leaves out.
	WithoutEvents []string
	// RecordKey is the record key that the entries have, or "" for any.
	RecordKey string
	// Search is what the entries' record key is or their record title
	// contains, whatever the case of its letters, or "" for any.
	Search string
	// From is the first moment that the query keeps, or the zero time.
	From time.Time
	// Until is the last moment that the query keeps, or the zero time.
	Until time.Time
	// Before is the ID of the entry before which the query starts, or "" for
	// the newest.
	Before string
	// Limit is how many entries the query returns at most.
	Limit int
}

// activities is an ActivityLogStore whose users the engine holds.
type activities interface {
	Record(ctx context.Context, activity Activity) error
	Prune(ctx context.Context, panel string, before time.Time) (int64, error)
	HasTable(ctx context.Context) (bool, error)
	HasRecordTitle(ctx context.Context) (bool, error)

	timeline(ctx context.Context, record ActivityRecord, page pagination.Page) (*pagination.CursorPaginator[storedActivity], error)
	list(ctx context.Context, query ActivityQuery) ([]storedActivity, error)
	find(ctx context.Context, panel string, ids []string) ([]storedActivity, error)
	actors(ctx context.Context, panel string) ([]auth.Authenticatable, error)
	// given is the store as the application gave it.
	given() any
}

type storedActivity struct {
	Activity
	id           string
	user         auth.Authenticatable
	impersonator auth.Authenticatable
	batchSize    int64
	createdAt    time.Time
	titled       bool
}

type activitiesOf[U auth.Authenticatable] struct{ ActivityLogStore[U] }

func (a activitiesOf[U]) given() any { return a.ActivityLogStore }

func (a activitiesOf[U]) timeline(ctx context.Context, record ActivityRecord, page pagination.Page) (*pagination.CursorPaginator[storedActivity], error) {
	entries, err := a.Timeline(ctx, record, page)
	if err != nil {
		return nil, err
	}

	return entries.Map(heldActivity[U]), nil
}

func (a activitiesOf[U]) list(ctx context.Context, query ActivityQuery) ([]storedActivity, error) {
	entries, err := a.List(ctx, query)

	return heldActivities(entries), err
}

func (a activitiesOf[U]) find(ctx context.Context, panel string, ids []string) ([]storedActivity, error) {
	entries, err := a.Find(ctx, panel, ids)

	return heldActivities(entries), err
}

func heldActivities[U any](entries []StoredActivity[U]) []storedActivity {
	held := make([]storedActivity, len(entries))
	for i, entry := range entries {
		held[i] = heldActivity(entry)
	}

	return held
}

func (a activitiesOf[U]) actors(ctx context.Context, panel string) ([]auth.Authenticatable, error) {
	found, err := a.Actors(ctx, panel)

	return users.HeldAll(found), err
}

func heldActivity[U any](entry StoredActivity[U]) storedActivity {
	return storedActivity{Activity: entry.Activity, id: entry.ID, user: users.Held(entry.User), impersonator: users.Held(entry.Impersonator), batchSize: entry.BatchSize, createdAt: entry.CreatedAt, titled: entry.Titled}
}

type panelActivity struct {
	log       activities
	page      *users.Named
	export    *users.Named
	retention time.Duration
	// The names that an entry of an earlier release may have of another list, which the boot finds.
	lastParts map[string]bool
}

// ActivityLog records the panel's writes and shows their timelines on View pages.
func (p *Panel[U]) ActivityLog(log ActivityLogStore[U]) *Panel[U] {
	p.engine.checks.sets("ActivityLog")
	p.engine.activity.log = nil
	if log = storeOrNone(log); log != nil {
		p.engine.activity.log = activitiesOf[U]{log}
	}
	return p
}

// ActivityLogPage gives the users whom the ability that ability returns
// allows the Activity page, as ActivityLogPage(policies.ViewActivity). It
// leaves out the entries of a record that the user may not View or whose
// ViewActivity refuses them, and under a tenant those of no record and no
// tenant, such as a login, whose user may not access it.
func (p *Panel[U]) ActivityLogPage[A ~func() auth.Ability[U]](ability A) *Panel[U] {
	p.engine.checks.sets("ActivityLogPage")
	if p.engine.activity.log == nil || ability == nil {
		p.engine.checks.problem(fmt.Errorf("ActivityLogPage needs ActivityLog and an access ability: add ActivityLog, and name who may open the page"))
	}
	p.engine.activity.page = users.NamedOf(ability)
	return p
}

// ActivityLogExport lets the users of the Activity page whom the ability that
// ability returns allows export the entries that it shows them, as
// ActivityLogExport(policies.ExportActivity). Nobody does without it.
func (p *Panel[U]) ActivityLogExport[A ~func() auth.Ability[U]](ability A) *Panel[U] {
	p.engine.checks.sets("ActivityLogExport")
	if p.engine.activity.page == nil || ability == nil {
		p.engine.checks.problem(fmt.Errorf("ActivityLogExport needs ActivityLogPage and an export ability: add ActivityLogPage, and name who may export"))
	}
	p.engine.activity.export = users.NamedOf(ability)
	return p
}

// ActivityLogRetention gives halogen:prune the age beyond which it removes entries.
func (p *Panel[U]) ActivityLogRetention(age time.Duration) *Panel[U] {
	p.engine.checks.sets("ActivityLogRetention")
	if p.engine.activity.log == nil || age <= 0 {
		p.engine.checks.problem(fmt.Errorf("ActivityLogRetention needs ActivityLog and a positive duration: add ActivityLog, and keep its entries for some time"))
	}
	p.engine.activity.retention = age
	return p
}

// WithoutActivityLog leaves this resource out of the log and hides its timelines.
func (r *Resource[M, U]) WithoutActivityLog() *Resource[M, U] {
	r.engine.withoutActivityLog = true
	return r
}

// Restorable lets a reader of a record's timeline who may update the record
// put back the earlier values of an entry's changes, through the record's
// form and its version.
func (r *Resource[M, U]) Restorable() *Resource[M, U] {
	r.engine.restorable = true
	return r
}

func (p *panel) activityFindings(ctx context.Context) []doctor.Finding {
	if p.activity.log == nil {
		return nil
	}
	exists, err := p.activity.log.HasTable(ctx)
	if err != nil {
		return []doctor.Finding{doctor.Blocker("Cannot read the activity log: " + err.Error())}
	}
	if !exists {
		return []doctor.Finding{doctor.Blocker("The activity log has no table: run its migration.")}
	}
	titled, err := p.activity.log.HasRecordTitle(ctx)
	if err != nil {
		return []doctor.Finding{doctor.Blocker("Cannot read the activity log: " + err.Error())}
	}
	if !titled {
		return []doctor.Finding{doctor.Blocker("The activity log's table has no `record_title` column, so the panel's writes fail: add it with a migration, as the upgrade guide to 0.8 shows, and run it.")}
	}
	return nil
}

func (p *panel) pruneActivity(ctx context.Context) error {
	if p.activity.retention == 0 {
		return nil
	}
	_, err := p.activity.log.Prune(ctx, p.rowsPath(), date.Now(ctx).UTC().Add(-p.activity.retention))

	return err
}

// ActivityURL returns the URL of the Activity page of the request's panel on
// ctx, filtered by actors when it names any.
func ActivityURL(ctx context.Context, actors ...auth.Authenticatable) (string, error) {
	location, err := panelURL(ctx, activitySlug, "index")

	return withActors(location, actors), err
}

func withActors(location string, actors []auth.Authenticatable) string {
	for i, actor := range actors {
		if i == 0 {
			location += "?"
		} else {
			location += "&"
		}
		location += "filter[user_id][]=" + url.QueryEscape(actor.AuthIdentifier())
	}

	return location
}

func (pg *resourcePages) viewWithActivity(r *web.Request, record any, page pages.ResourcesView, keyed inertia.Props) *web.Response {
	log := pg.panel.activity
	res := pg.resource
	if log.log == nil || !res.hasActivityLog() {
		return pages.Render(page, keyed)
	}
	allowed, err := isAllowed(res.authorizeActivity(r, record))
	if err != nil {
		return web.Fail(err)
	}
	if !allowed {
		return pages.Render(page, keyed)
	}
	key, err := res.recordKeyOf(record)
	if err != nil {
		return web.Fail(err)
	}
	page.HasActivity = new(true)
	page.Activity = pg.activityTimeline(r, fmt.Sprint(key), record)
	if log.page != nil {
		can, err := log.page.Allows(r)
		if err != nil {
			return web.Fail(err)
		}
		if can {
			location, err := ActivityURL(r)
			if err != nil {
				return web.Fail(err)
			}
			page.ActivityURL = schema.NewNullable(location + "?filter[resource][]=" + url.QueryEscape(res.logName()) + "&filter[record_key]=" + url.QueryEscape(fmt.Sprint(key)))
		}
	}
	return pages.Render(page, keyed)
}

func (r *resource) hasActivityLog() bool { return !r.withoutActivityLog }

func (r *resource) activityProblems() []error {
	if r.restorable && r.withoutActivityLog {
		return []error{errors.New("its Restorable puts back values that the activity log kept, which its WithoutActivityLog leaves out: remove one of them")}
	}

	return nil
}

func (r *resource) authorizeActivity(ctx context.Context, record any) error {
	if r.policy.viewActivity == nil {
		return nil
	}
	return r.asks(ctx, "view_activity", r.policy.viewActivity, record)
}

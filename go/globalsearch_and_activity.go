package halogen

import (
	"context"
	"fmt"
	"net/url"
	"reflect"
	"slices"
	"strings"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/event"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

func (r *Resource[M, U]) scopedKeys(ctx context.Context, column string) any {
	return r.scoped(ctx).Select(column)
}

// No URL names the parent here, so the parents' scope and View policy are checked before any child is returned.
func (r *Resource[M, U]) underParents(ctx context.Context, q *model.Builder[M]) *model.Builder[M] {
	if r.nested != nil {
		q = q.WhereIn(r.search.parent.ForeignKey, r.nested.parent.scopedKeys(ctx, r.search.parent.OwnerKey)).With(r.search.parent.Name)
	}
	return q
}

func (r *Resource[M, U]) forParent(ctx context.Context, record *M) (*Resource[M, U], error) {
	if r.nested == nil {
		return r, nil
	}
	owner := reflect.ValueOf(record).Elem().FieldByIndex(r.search.parent.Index)
	if owner.IsNil() {
		return nil, nil
	}
	if ok, err := isAllowed(r.nested.parent.authorize(ctx, schema.RecordAbilityView, owner.Interface())); !ok {
		return nil, err
	}
	key, err := r.nested.parent.routeKeyOf(owner.Interface())
	if err != nil {
		return nil, err
	}
	bound, nested := *r, *r.nested
	nested.key, nested.slug = key, r.labels.Slug
	bound.nested = &nested
	return &bound, nil
}

// ActivityLog is the panel's history, implemented by package activitylog.
type ActivityLog[U auth.Authenticatable] interface {
	HasTable(context.Context) (bool, error)
	Listen(*laravel.Registrar, ActivityPanel[U])
	Index(*web.Request, ActivityPanel[U]) *web.Response
	Timeline(*web.Request, ActivityPanel[U], ActivityResource, string) *inertia.Prop
	Prune(context.Context, string, time.Time) error
}

// ActivityPanel supplies the log with the panel's resources and presentation.
type ActivityPanel[U auth.Authenticatable] struct {
	Path      string
	Resources []ActivityResource
	IsCurrent func(context.Context) bool
	User      func(*U) (schema.PanelUser, error)
	Message   func(context.Context, string, map[string]string) string
	Choice    func(context.Context, string, int) string
}

type panelActivity[U auth.Authenticatable] struct {
	log       ActivityLog[U]
	page      func() auth.Ability[U]
	retention time.Duration
}

// ActivityLog records the panel's writes and shows their timelines on View pages.
func (p *Panel[U]) ActivityLog(log ActivityLog[U]) *Panel[U] {
	p.checks.sets("ActivityLog")
	p.activity.log = storeOrNone(log)
	return p
}

// ActivityLogPage gives the users whom the ability that ability returns
// allows the Activity page, as ActivityLogPage(policies.ViewActivity).
func (p *Panel[U]) ActivityLogPage(ability func() auth.Ability[U]) *Panel[U] {
	p.checks.sets("ActivityLogPage")
	if p.activity.log == nil || ability == nil {
		p.checks.problem(fmt.Errorf("ActivityLogPage needs ActivityLog and an access ability"))
	}
	p.activity.page = ability
	return p
}

// ActivityLogRetention gives halogen:prune the age beyond which it removes entries.
func (p *Panel[U]) ActivityLogRetention(age time.Duration) *Panel[U] {
	p.checks.sets("ActivityLogRetention")
	if p.activity.log == nil || age <= 0 {
		p.checks.problem(fmt.Errorf("ActivityLogRetention needs ActivityLog and a positive duration"))
	}
	p.activity.retention = age
	return p
}

// WithoutActivityLog leaves this resource out of the log and hides its timelines.
func (r *Resource[M, U]) WithoutActivityLog() *Resource[M, U] {
	r.withoutActivityLog = true
	return r
}

// ActivityResource is a resource of the panel as its activity log reads it.
type ActivityResource struct {
	// Labels are the resource's slug, which its entries name, and its
	// labels.
	Labels Labels
	// Logged is whether the log records the resource's writes, which its
	// WithoutActivityLog turns off.
	Logged bool
	// AuthorizeViewAny checks whether the user on ctx may list the
	// resource's records.
	AuthorizeViewAny func(ctx context.Context) error
	// Reach returns, by key, the records of keys that the user on ctx may
	// view, with their View page's URL, and those that are gone.
	Reach func(ctx context.Context, keys []string) (map[string]ActivityReach, error)
	// Schema returns the resource's schema as the user on ctx sees it, and
	// the function that hides from a record the fields they may not see.
	Schema func(ctx context.Context) (schema.Resource, func(schema.ResourceRecord), error)
}

func activityResourceOf(resource anyResource) ActivityResource {
	return ActivityResource{
		Labels:           resource.Labels(),
		Logged:           resource.hasActivityLog(),
		AuthorizeViewAny: resource.authorizeViewAny,
		Reach:            resource.activityReach,
		Schema:           resource.activitySchema,
	}
}

func (p *Panel[U]) activityPanel() ActivityPanel[U] {
	resources := make([]ActivityResource, len(p.resources))
	for i, resource := range p.resources {
		resources[i] = activityResourceOf(resource)
	}

	return ActivityPanel[U]{Path: p.path, Resources: resources, User: p.panelUser, Message: p.trans, Choice: p.transChoice,
		IsCurrent: func(ctx context.Context) bool { return ctx.Value(panelKey{}) == p }}
}

func (p *Panel[U]) listenForActivity(app *laravel.Registrar) {
	if p.activity.log != nil {
		p.activity.log.Listen(app, p.activityPanel())
	}
}

func (p *Panel[U]) activityFindings(ctx context.Context) []string {
	if p.activity.log == nil {
		return nil
	}
	exists, err := p.activity.log.HasTable(ctx)
	if err != nil {
		return []string{"Cannot read the activity log: " + err.Error()}
	}
	if !exists {
		return []string{"The activity log has no table: run its migration."}
	}
	return nil
}

func (p *Panel[U]) pruneActivity(ctx context.Context) error {
	if p.activity.retention == 0 {
		return nil
	}
	return p.activity.log.Prune(ctx, p.path, date.Now(ctx).UTC().Add(-p.activity.retention))
}

const activitySlug = "activity"

func (p *Panel[U]) activityRoute(route *routing.Router) {
	if p.activity.page != nil {
		route.Get("/"+activitySlug, func(r *web.Request) *web.Response {
			if err := auth.Authorize(r, p.activity.page()); err != nil {
				return web.Fail(err)
			}
			return p.activity.log.Index(r, p.activityPanel())
		}).Name(activitySlug + ".index")
	}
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

func (pg *resourcePages[U]) viewWithActivity(r *web.Request, record any, page pages.ResourcesView, keyed inertia.Props) *web.Response {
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
	page.Activity = log.log.Timeline(r, pg.panel.activityPanel(), activityResourceOf(res), fmt.Sprint(key))
	if log.page != nil {
		can, err := isAllowed(auth.Authorize(r, log.page()))
		if err != nil {
			return web.Fail(err)
		}
		if can {
			location, err := ActivityURL(r)
			if err != nil {
				return web.Fail(err)
			}
			page.ActivityURL = schema.NewNullable(location + "?filter[resource][]=" + url.QueryEscape(ActivityResourceSlug(res.Labels().Slug)) + "&search=" + url.QueryEscape(fmt.Sprint(key)))
		}
	}
	return pages.Render(page, keyed)
}

// ActivityResourceSlug returns a nested resource's registered slug from
// the path of a write, independent of the parent's route key.
func ActivityResourceSlug(slug string) string {
	return slug[strings.LastIndexByte(slug, '/')+1:]
}

func (r *Resource[M, U]) hasActivityLog() bool { return !r.withoutActivityLog }

func (r *Resource[M, U]) authorizeActivity(ctx context.Context, record any) error {
	if r.policy.ViewActivity == nil {
		return nil
	}
	return auth.Authorize(ctx, r.policy.ViewActivity(record.(*M)))
}

func (r *Resource[M, U]) activitySchema(ctx context.Context) (schema.Resource, func(schema.ResourceRecord), error) {
	access, err := r.fieldAccess(ctx)
	if err != nil {
		return schema.Resource{}, nil, err
	}
	declared := r.declared
	if declared.Table.RecordActions, err = actionSchema(ctx, r.actions.bound[placeRecord]); err != nil {
		return schema.Resource{}, nil, err
	}
	if declared.Table.ToolbarActions, err = actionSchema(ctx, r.actions.bound[placeToolbar]); err != nil {
		return schema.Resource{}, nil, err
	}
	added, err := r.additions(ctx)
	if err != nil {
		return schema.Resource{}, nil, err
	}
	declared.Table.RecordActions = append(declared.Table.RecordActions, added.RecordActions...)
	declared.Table.ToolbarActions = append(declared.Table.ToolbarActions, added.ToolbarActions...)
	declared.Table.Columns = slices.Concat(declared.Table.Columns, added.Columns)
	form, err := bind.Adjust(ctx, r.adjustments, declared.Form)
	declared.Form = access.Form(form)
	return declared, access.Hide, err
}

// ActivityReach distinguishes a deleted record from a visible record
// without a link, such as a nested resource.
type ActivityReach struct {
	URL  *string
	Gone bool
}

// Only a deleted record falls back to the tenant recorded at write time.
func (r *Resource[M, U]) activityReach(ctx context.Context, keys []string) (map[string]ActivityReach, error) {
	rows, err := r.underParents(ctx, r.scoped(ctx)).WhereIn(r.keyColumn, keys).Get(ctx)
	if err != nil {
		return nil, err
	}
	reached := map[string]ActivityReach{}
	for i := range rows {
		record := &rows[i]
		parent, err := r.forParent(ctx, record)
		if err != nil {
			return nil, err
		}
		if parent == nil {
			continue
		}
		allowed, err := isAllowed(r.authorize(ctx, schema.RecordAbilityView, record))
		if err != nil {
			return nil, err
		}
		if !allowed {
			continue
		}
		id, err := r.recordKeyOf(record)
		if err != nil {
			return nil, err
		}
		var link *string
		if r.nested == nil && !r.simple {
			location, err := r.ViewURL(ctx, record)
			if err != nil {
				return nil, err
			}
			link = &location
		}
		reached[fmt.Sprint(id)] = ActivityReach{URL: link}
	}
	if len(rows) < len(keys) {
		live, err := model.Query[M]().Select(r.keyColumn).WhereIn(r.keyColumn, keys).Get[M](ctx)
		if err != nil {
			return nil, err
		}
		existing := map[string]bool{}
		for i := range live {
			id, err := r.recordKeyOf(&live[i])
			if err != nil {
				return nil, err
			}
			existing[fmt.Sprint(id)] = true
		}
		for _, key := range keys {
			if !existing[key] {
				reached[key] = ActivityReach{Gone: true}
			}
		}
	}
	return reached, nil
}

type batchKey struct{}

type actionSnapshot struct {
	id     any
	before schema.ResourceRecord
	fields []string
	err    error
}

func (r *Resource[M, U]) activityFields() []string {
	if r.activitySource != nil {
		return r.activitySource.activityFields()
	}
	var fields []string
	for _, input := range r.inputs {
		if input.Link == nil && !input.Password && !input.CurrentPassword && input.Upload == nil {
			fields = append(fields, input.Field.Column)
		}
	}
	return fields
}

func snapshotOf(res anyResource, record any) actionSnapshot {
	s := actionSnapshot{}
	s.id, s.err = res.recordKeyOf(record)
	if s.err == nil {
		s.fields = res.activityFields()
		s.before, s.err = wire.Record(record)
	}
	return s
}

func (s actionSnapshot) changes(record any) ([]FieldChange, error) {
	if s.err != nil {
		return nil, s.err
	}
	var after schema.ResourceRecord
	if record != nil {
		var err error
		after, err = wire.Record(record)
		if err != nil {
			return nil, err
		}
	}
	var changes []FieldChange
	for _, name := range s.fields {
		old, ok := s.before[name]
		if !ok {
			old = masked
		}
		next, ok := after[name]
		if record == nil {
			next = []byte("null")
		} else if !ok {
			next = masked
		}
		if record == nil || !sameJSON(old, next) {
			changes = append(changes, FieldChange{Field: name, Old: old, New: next})
		}
	}
	return changes, nil
}

func (s actionSnapshot) dispatch(ctx context.Context, record any, slug, key, name, batch string) error {
	changes, err := s.changes(record)
	if err != nil {
		return err
	}
	if err := keepUndo(ctx, key, changes); err != nil {
		return err
	}
	if s.id != nil {
		key = fmt.Sprint(s.id)
	}
	if batch != "" {
		return event.Dispatch(ctx, BulkActionRan{Panel: panelOf(ctx), Resource: slug, Key: key, Action: name, Actor: auth.ID(ctx), Changes: changes, Batch: batch})
	}
	return event.Dispatch(ctx, ActionRan{Panel: panelOf(ctx), Resource: slug, Key: key, Action: name, Actor: auth.ID(ctx), Changes: changes})
}

func (pg *resourcePages[U]) deleteWithEvent(ctx context.Context, writes anyResource, record any, name, batch string) error {
	snapshot := snapshotOf(pg.resource, record)
	if err := writes.destroy(ctx, record); err != nil {
		return err
	}
	return snapshot.dispatch(ctx, nil, pg.resource.Labels().Slug, "", name, batch)
}

func (r *Resource[M, U]) dispatchDeleted(ctx context.Context, record *M, key any) error {
	changes, err := snapshotOf(r, record).changes(nil)
	if err != nil {
		return err
	}
	return event.Dispatch(ctx, RecordDeleted{Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Actor: auth.ID(ctx), Changes: changes})
}

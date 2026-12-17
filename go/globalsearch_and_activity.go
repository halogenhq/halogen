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
	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

func (r *resource) scopedKeys(ctx context.Context, column string) any {
	return r.scoped(ctx).Select(column)
}

// No URL names the parent here, so the parents' scope and View policy are checked before any child is returned.
func (r *resource) underParents(ctx context.Context, q rows.Rows) rows.Rows {
	if r.nested != nil {
		q = q.WhereIn(r.search.parent.ForeignKey, r.nested.parent.scopedKeys(ctx, r.search.parent.OwnerKey)).With(r.search.parent.Name)
	}
	return q
}

func (r *resource) forParent(ctx context.Context, record any) (*resource, error) {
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

// ActivityPanel supplies the log with the panel's resources, pages and presentation.
type ActivityPanel[U auth.Authenticatable] struct {
	Path      string
	Resources []ActivityResource
	Pages     []ActivityPage
	IsCurrent func(context.Context) bool
	User      func(*U) (schema.PanelUser, error)
	Message   func(context.Context, string, map[string]string) string
	Choice    func(context.Context, string, int) string
}

// activityLog is an ActivityLog, which a panel hands itself in the types of its users.
type activityLog interface {
	HasTable(ctx context.Context) (bool, error)
	Prune(ctx context.Context, panel string, before time.Time) error
	listen(app *laravel.Registrar, p *panel)
	index(r *web.Request, p *panel) *web.Response
	timeline(r *web.Request, p *panel, resource ActivityResource, key string) *inertia.Prop
}

type activityOf[U auth.Authenticatable] struct{ ActivityLog[U] }

func (a activityOf[U]) listen(app *laravel.Registrar, p *panel) {
	a.Listen(app, activityPanelOf[U](p))
}

func (a activityOf[U]) index(r *web.Request, p *panel) *web.Response {
	return a.Index(r, activityPanelOf[U](p))
}

func (a activityOf[U]) timeline(r *web.Request, p *panel, resource ActivityResource, key string) *inertia.Prop {
	return a.Timeline(r, activityPanelOf[U](p), resource, key)
}

type panelActivity struct {
	log       activityLog
	page      users.Check
	retention time.Duration
}

// ActivityLog records the panel's writes and shows their timelines on View pages.
func (p *Panel[U]) ActivityLog(log ActivityLog[U]) *Panel[U] {
	p.engine.checks.sets("ActivityLog")
	p.engine.activity.log = nil
	if log = storeOrNone(log); log != nil {
		p.engine.activity.log = activityOf[U]{log}
	}
	return p
}

// ActivityLogPage gives the users whom the ability that ability returns
// allows the Activity page, as ActivityLogPage(policies.ViewActivity).
func (p *Panel[U]) ActivityLogPage(ability func() auth.Ability[U]) *Panel[U] {
	p.engine.checks.sets("ActivityLogPage")
	if p.engine.activity.log == nil || ability == nil {
		p.engine.checks.problem(fmt.Errorf("ActivityLogPage needs ActivityLog and an access ability"))
	}
	p.engine.activity.page = users.CheckOf(ability)
	return p
}

// ActivityLogRetention gives halogen:prune the age beyond which it removes entries.
func (p *Panel[U]) ActivityLogRetention(age time.Duration) *Panel[U] {
	p.engine.checks.sets("ActivityLogRetention")
	if p.engine.activity.log == nil || age <= 0 {
		p.engine.checks.problem(fmt.Errorf("ActivityLogRetention needs ActivityLog and a positive duration"))
	}
	p.engine.activity.retention = age
	return p
}

// WithoutActivityLog leaves this resource out of the log and hides its timelines.
func (r *Resource[M, U]) WithoutActivityLog() *Resource[M, U] {
	r.engine.withoutActivityLog = true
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

// ActivityPage is a schema page whose form saves, as the activity log reads
// it.
type ActivityPage struct {
	// Path is the page's path under the panel, such as website/settings,
	// which its entries hold as their resource.
	Path string
	// Title returns the page's title for the request on ctx.
	Title func(ctx context.Context) string
	// Logged is whether the log records the page's saves, which its
	// WithoutActivityLog turns off.
	Logged bool
	// IsProfile is whether the page is the panel's profile page, which shows
	// each user their own account alone.
	IsProfile bool
	// Authorize checks whether the user on ctx may open the page.
	Authorize func(ctx context.Context) error
	// Form returns the page's form as the user on ctx sees it, and the
	// function that hides from a record the fields they may not see.
	Form func(ctx context.Context) (schema.Form, func(schema.ResourceRecord), error)
}

func (pg *schemaPage) activityForm(ctx context.Context) (schema.Form, func(schema.ResourceRecord), error) {
	access, err := bind.ResolveAccess(ctx, pg.inputs)
	if err != nil {
		return schema.Form{}, nil, err
	}
	entries, err := bind.ResolveEntryAccess(ctx, pg.entries)
	if err != nil {
		return schema.Form{}, nil, err
	}
	access = access.Hiding(entries)
	form, err := bind.Adjust(ctx, pg.adjustments, pg.declared)

	return access.Form(form), access.Hide, err
}

func activityResourceOf(resource *resource) ActivityResource {
	return ActivityResource{
		Labels:           resource.Labels(),
		Logged:           resource.hasActivityLog(),
		AuthorizeViewAny: resource.authorizeViewAny,
		Reach:            resource.activityReach,
		Schema:           resource.activitySchema,
	}
}

func activityPanelOf[U auth.Authenticatable](p *panel) ActivityPanel[U] {
	resources := make([]ActivityResource, len(p.resources))
	for i, resource := range p.resources {
		resources[i] = activityResourceOf(resource)
	}

	var pages []ActivityPage
	for _, page := range p.pages {
		if page.submit != nil {
			pages = append(pages, ActivityPage{
				Path: page.path(), Title: page.pageTitle, Logged: !page.unlogged, IsProfile: page == p.profile,
				Authorize: page.allows, Form: page.activityForm,
			})
		}
	}

	return ActivityPanel[U]{Path: p.path, Resources: resources, Pages: pages, User: func(user *U) (schema.PanelUser, error) { return p.panelUser(users.Held(user)) }, Message: p.trans, Choice: p.transChoice,
		IsCurrent: func(ctx context.Context) bool { return ctx.Value(panelKey{}) == p }}
}

func (p *panel) listenForActivity(app *laravel.Registrar) {
	if p.activity.log != nil {
		p.activity.log.listen(app, p)
	}
}

func (p *panel) activityFindings(ctx context.Context) []string {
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

func (p *panel) pruneActivity(ctx context.Context) error {
	if p.activity.retention == 0 {
		return nil
	}
	return p.activity.log.Prune(ctx, p.path, date.Now(ctx).UTC().Add(-p.activity.retention))
}

const activitySlug = "activity"

func (p *panel) activityRoute(route *routing.Router) {
	if p.activity.page != nil {
		route.Get("/"+activitySlug, func(r *web.Request) *web.Response {
			if err := p.activity.page(r); err != nil {
				return web.Fail(err)
			}
			return p.activity.log.index(r, p)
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
	page.Activity = log.log.timeline(r, pg.panel, activityResourceOf(res), fmt.Sprint(key))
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

func (r *resource) hasActivityLog() bool { return !r.withoutActivityLog }

func (r *resource) authorizeActivity(ctx context.Context, record any) error {
	if r.policy.viewActivity == nil {
		return nil
	}
	return r.asksAlone(ctx, r.policy.viewActivity, record)
}

func (r *resource) activitySchema(ctx context.Context) (schema.Resource, func(schema.ResourceRecord), error) {
	access, err := r.hidingAccess(ctx)
	if err != nil {
		return schema.Resource{}, nil, err
	}
	// The timeline has no related record to ask its policy about.
	for _, input := range r.inputs {
		if !editsRelated(input) {
			continue
		}
		related, err := childResource(ctx, input.Children)
		if err != nil {
			return schema.Resource{}, nil, err
		}
		lists, err := isAllowed(related.authorizeViewAny(ctx))
		if err != nil {
			return schema.Resource{}, nil, err
		}
		if !lists {
			access = access.Without(input.Field.Column)
		}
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
func (r *resource) activityReach(ctx context.Context, keys []string) (map[string]ActivityReach, error) {
	if r.isStored() {
		return r.storedReach(ctx, keys)
	}
	found, err := r.underParents(ctx, r.scoped(ctx)).WhereIn(r.keyColumn, keys).Get(ctx)
	if err != nil {
		return nil, err
	}
	reached := map[string]ActivityReach{}
	for _, record := range found {
		parent, err := r.forParent(ctx, record)
		if err != nil {
			return nil, err
		}
		if parent == nil {
			continue
		}
		id, err := r.recordKeyOf(record)
		if err != nil {
			return nil, err
		}
		if err := r.reach(ctx, reached, fmt.Sprint(id), record); err != nil {
			return nil, err
		}
	}
	if len(found) < len(keys) {
		live, err := r.model.Query().WhereIn(r.keyColumn, keys).Reading(ctx, r.keyColumn)
		if err != nil {
			return nil, err
		}
		existing := map[string]bool{}
		for _, record := range live {
			id, err := r.recordKeyOf(record)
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

// A record that the store doesn't find may be outside the user's reach as well as gone, so its entries stay hidden.
func (r *resource) storedReach(ctx context.Context, keys []string) (map[string]ActivityReach, error) {
	reached := map[string]ActivityReach{}
	if r.records.find == nil {
		return reached, nil
	}
	for _, key := range keys {
		record, err := r.records.find(ctx, key)
		if err != nil {
			return nil, err
		}
		if record == nil {
			continue
		}
		if err := r.reach(ctx, reached, key, record); err != nil {
			return nil, err
		}
	}

	return reached, nil
}

// The policy alone says who reads a record's entries: a resource without a View page has no link for them.
func (r *resource) reach(ctx context.Context, reached map[string]ActivityReach, key string, record any) error {
	allowed, err := isAllowed(r.authorize(ctx, schema.RecordAbilityView, record))
	if err != nil || !allowed {
		return err
	}
	if r.nested != nil || r.simple || r.withoutView {
		reached[key] = ActivityReach{}
		return nil
	}
	location, err := r.viewURL(ctx, record)
	reached[key] = ActivityReach{URL: &location}

	return err
}

type batchKey struct{}

type actionSnapshot struct {
	id     any
	before schema.ResourceRecord
	fields []string
	err    error
}

func (r *resource) activityFields() []string {
	if r.activitySource != nil {
		return r.activitySource.activityFields()
	}
	var fields []string
	for _, input := range r.inputs {
		if input.Link == nil && input.Children == nil && !input.Field.Extra && !input.Password && !input.CurrentPassword && input.Upload == nil {
			fields = append(fields, input.Field.Column)
		}
	}
	return fields
}

func snapshotOf(res *resource, record any) actionSnapshot {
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
		return dispatchWrite(ctx, BulkActionRan{Panel: panelOf(ctx), Resource: slug, Key: key, Action: name, Actor: auth.ID(ctx), Changes: changes, Batch: batch})
	}
	return dispatchWrite(ctx, ActionRan{Panel: panelOf(ctx), Resource: slug, Key: key, Action: name, Actor: auth.ID(ctx), Changes: changes})
}

func (pg *resourcePages) deleteWithEvent(ctx context.Context, writes *resource, record any, name, batch string) error {
	snapshot := snapshotOf(pg.resource, record)
	if err := writes.destroy(ctx, record); err != nil {
		return err
	}
	return snapshot.dispatch(ctx, nil, pg.resource.Labels().Slug, "", name, batch)
}

func (r *resource) dispatchDeleted(ctx context.Context, record any, key any) error {
	changes, err := snapshotOf(r, record).changes(nil)
	if err != nil {
		return err
	}
	return dispatchWrite(ctx, RecordDeleted{Panel: panelOf(ctx), Resource: r.labels.Slug, Key: key, Actor: auth.ID(ctx), Changes: changes})
}

package halogen

import (
	"context"
	"fmt"
	"net/url"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// nestedSlugs are the second segments of a record's own paths, which a
// nested resource's slug would answer in their place.
var nestedSlugs = []string{"create", "edit", "columns", "fields", "actions", "action-downloads", "relations", "discussion", "access-tokens", "ai-clients"}

// nesting is where a nested resource's records live: under a record of its
// parent resource, whose key their belongs-to relationship holds. Bound to
// a request, it holds the parent record that the URL names.
type nesting[M any] struct {
	parent       AnyResource
	relationship func(probe *bind.Probe, p *M) (bind.Relation, error)
	// title returns a parent record's title, and owner the value of its
	// column that the relationship's foreign key holds.
	title func(record any) (string, error)
	owner func(record any, column string) (any, error)
	// What Boot resolves.
	foreignKey string
	ownerKey   string
	field      []int
	// What a request binds: the parent record, its route key, and the
	// resource's own slug, under the record's path in a bound one's. Under
	// names the route key alone, or why it can't, unnamed.
	key     string
	record  any
	slug    string
	unnamed error
}

// ParentResource nests the resource under the records of parent, through
// the belongs-to relationship that relationship points at: its list is at
// {parent}/{record}/{slug}, as meetups/6/agenda-items, and each of its
// records' pages follow under it, with the parent's breadcrumbs. Each
// request finds the parent record within parent's scope, a 404 outside it,
// and checks that parent's policy lets the user view it, a 403 otherwise;
// the resource then reads and writes only that record's related records,
// and a create sets the relationship's foreign key. The panel registers
// the resource beside its parent, and leaves its item out of the sidebar:
// the parent's sub-navigation leads to it.
//
//	agenda.ParentResource(meetups, func(a *models.AgendaItem) **models.Meetup { return &a.Meetup })
func (r *Resource[M, U]) ParentResource[P any](parent *Resource[P, U], relationship func(m *M) **P) *Resource[M, U] {
	r.nested = &nesting[M]{
		parent: parent,
		relationship: func(probe *bind.Probe, p *M) (bind.Relation, error) {
			return probe.Relation(relationship(p))
		},
		title: parent.recordTitle,
		owner: columnValue,
	}

	return r
}

// parentResource returns the resource that the resource nests under, or
// nil.
func (r *Resource[M, U]) parentResource() AnyResource {
	if r.nested == nil {
		return nil
	}

	return r.nested.parent
}

// parentOf returns the resource that resource nests under, or nil.
func parentOf(resource AnyResource) AnyResource {
	if nested, ok := resource.(interface{ parentResource() AnyResource }); ok {
		return nested.parentResource()
	}

	return nil
}

// nestedProblems resolves the relationship that a nested resource's records
// belong to their parent's through.
func (r *Resource[M, U]) nestedProblems(probe *bind.Probe, p *M) []error {
	if r.parentBadge != nil && (r.nested == nil || r.parentType != r.nested.parent.(interface{ modelType() reflect.Type }).modelType()) {
		return []error{fmt.Errorf("ParentNavigationBadgeFunc needs the model of its ParentResource")}
	}
	if r.nested == nil {
		return nil
	}
	if r.badge != nil {
		return []error{fmt.Errorf("a nested resource needs ParentNavigationBadgeFunc instead of NavigationBadgeFunc")}
	}
	if r.IsSimple() {
		return []error{fmt.Errorf("a nested resource cannot be simple")}
	}
	relation, err := r.nested.relationship(probe, p)
	if err != nil {
		return []error{fmt.Errorf("its ParentResource: %w", err)}
	}
	if relation.Kind != "belongs_to" {
		return []error{fmt.Errorf("its ParentResource's relationship %s is %s: point it at the belongs-to relationship to the parent's model", relation.FieldName, relation.Kind)}
	}
	index := slices.IndexFunc(db.Fields(reflect.TypeFor[M]()), func(field db.Field) bool { return field.Column == relation.ForeignKey })
	if index < 0 {
		return []error{fmt.Errorf("its ParentResource's relationship %s holds its key in %s, which isn't a column of %s", relation.FieldName, relation.ForeignKey, reflect.TypeFor[M]().Name())}
	}
	r.nested.foreignKey, r.nested.ownerKey = relation.ForeignKey, relation.OwnerKey
	r.nested.field = db.Fields(reflect.TypeFor[M]())[index].Index

	return nil
}

// nestedProblems returns what keeps the panel's nested resource from
// working: a parent that the panel doesn't register, a parent that nests
// itself, and a slug that a record's own path takes.
func (p *Panel[U]) nestedProblems(resource AnyResource, owner string) []error {
	var problems []error
	parent, slug := parentOf(resource), resource.Labels().Slug
	if !slices.Contains(p.resources, parent) {
		problems = append(problems, fmt.Errorf("halogen: %s nests under the %s resource, which the panel doesn't register: register it before", owner, parent.Labels().Slug))
	} else if parentOf(parent) != nil {
		problems = append(problems, fmt.Errorf("halogen: %s nests under the %s resource, which nests under another: nest it under a resource of the panel's own", owner, parent.Labels().Slug))
	}
	if slices.Contains(nestedSlugs, slug) {
		problems = append(problems, fmt.Errorf("halogen: %s has the slug %s, which a record's own path takes under its parent: give it another with Slug", owner, slug))
	}
	for _, other := range p.resources {
		if other != resource && parentOf(other) == parent && other.Labels().Slug == slug {
			problems = append(problems, fmt.Errorf("halogen: %s shares the slug %s with another resource nested under %s: give one another with Slug", owner, slug, parent.Labels().Slug))
			break
		}
	}

	return problems
}

// nestUnder returns the resource bound to its parent record whose route
// key is key, which the request on ctx names under base: its records are
// that record's, and its slug and breadcrumbs are under that record's
// page. A record outside the parent's scope is a 404, and one that the
// parent's policy doesn't let the user view a 403.
func (r *Resource[M, U]) nestUnder(ctx context.Context, base, key string) (AnyResource, error) {
	parent := r.nested.parent
	record, err := parent.Find(ctx, key)
	if err != nil {
		return nil, err
	}
	if err := parent.Authorize(ctx, schema.RecordAbilityView, record); err != nil {
		return nil, err
	}
	owner, err := r.nested.owner(record, r.nested.ownerKey)
	if err != nil {
		return nil, err
	}
	title, err := r.nested.title(record)
	if err != nil {
		return nil, err
	}
	bound := *r
	nested := *r.nested
	nested.key, nested.record, nested.slug = key, record, r.labels.Slug
	bound.nested = &nested
	foreignKey, field := r.nested.foreignKey, r.nested.field
	bound.relation = &relationBinding[M]{
		related: func() *model.Builder[M] { return model.Query[M]().Where(foreignKey, "=", owner) },
		fill: func(record *M) error {
			return setField(reflect.ValueOf(record).Elem().FieldByIndex(field), owner)
		},
	}
	labels := parent.Labels().In(ctx)
	path := labels.Slug + "/" + url.PathEscape(key)
	bound.labels.Slug = path + "/" + r.labels.Slug
	bound.declared.Slug = bound.labels.Slug
	bound.declared.Breadcrumbs = []schema.Breadcrumb{{Title: labels.NavigationLabel, URL: new(base + "/" + labels.Slug)}}
	if title != "" {
		bound.declared.Breadcrumbs = append(bound.declared.Breadcrumbs, schema.Breadcrumb{Title: title, URL: new(base + "/" + path)})
	}
	if c := clusterOf(parent); c != nil {
		bound.declared.Breadcrumbs = append([]schema.Breadcrumb{c.crumb(ctx, base)}, bound.declared.Breadcrumbs...)
	}

	return &bound, nil
}

// nestedRoute returns the name of the nested resource's routes under its
// parent's, and the parent record's route key, which a bound resource's
// URLs name, or false for a resource that nests under none, and why Under
// couldn't name the parent record.
func (r *Resource[M, U]) nestedRoute() (string, string, bool, error) {
	if r.nested == nil {
		return "", "", false, nil
	}
	if r.nested.unnamed != nil {
		return "", "", false, r.nested.unnamed
	}
	if r.nested.key == "" {
		return "", "", false, fmt.Errorf("halogen: the %s resource's URLs are under a record of the %s resource: name it with Under", r.labels.Slug, r.nested.parent.Labels().Slug)
	}

	return r.nested.parent.Labels().Slug + "/" + r.nested.slug, r.nested.key, true, nil
}

// Under returns the nested resource with its URLs under parent, a record of
// the resource that it nests under, for a link from outside its parent
// record's pages, such as a meetup's agenda from the calendar:
//
//	agenda.Under(&meetup).IndexURL(ctx)
//
// Its URLs fail when the resource nests under no resource of P.
func (r *Resource[M, U]) Under[P any](parent *P) *Resource[M, U] {
	bound := *r
	if r.nested == nil {
		bound.nested = &nesting[M]{unnamed: fmt.Errorf("halogen: the %s resource nests under no resource: drop Under", r.labels.Slug)}
		return &bound
	}
	nested := *r.nested
	bound.nested = &nested
	if !nested.isParent(reflect.TypeFor[P]()) {
		nested.unnamed = fmt.Errorf("halogen: the %s resource nests under the %s resource, whose records aren't %s", r.labels.Slug, nested.parent.Labels().Slug, reflect.TypeFor[P]())
		return &bound
	}
	nested.key, nested.unnamed = "", nil
	key, err := nested.parent.RouteKey(parent)
	nested.key, nested.slug, nested.unnamed = key, r.labels.Slug, err

	return &bound
}

// isParent reports whether model is the model of the records that the
// resource nests under.
func (n *nesting[M]) isParent(model reflect.Type) bool {
	typed, ok := n.parent.(interface{ modelType() reflect.Type })

	return ok && typed.modelType() == model
}

// columnValue returns the value of record's field of column.
func columnValue(record any, column string) (any, error) {
	value := reflect.ValueOf(record)
	for value.Kind() == reflect.Pointer {
		value = value.Elem()
	}
	for _, field := range db.Fields(value.Type()) {
		if field.Column == column {
			return value.FieldByIndex(field.Index).Interface(), nil
		}
	}

	return nil, fmt.Errorf("halogen: %s has no column %s", value.Type(), column)
}

// nestedResource is a resource that a request binds to its parent record.
type nestedResource interface {
	nestUnder(ctx context.Context, base, key string) (AnyResource, error)
}

// nestedRoutes registers the routes of each resource nested under parent,
// under {parent}/{parent}/{slug}, named as the parent's routes, then the
// nested resource's slug: halogen.<panel>.meetups.agenda-items.index. Its
// create and its records' View pages answer through the parent's
// record's routes, whose shape they share.
func (p *Panel[U]) nestedRoutes(route *routing.Router, parent AnyResource) {
	for _, child := range p.nestedUnder(parent) {
		slug := child.Labels().Slug
		pages := &resourcePages[U]{panel: p, resource: child}
		route.Prefix("/{parent}/" + slug).Name(slug + ".").Middleware(p.resourceGate(child)).Group(func(route *routing.Router) {
			p.recordRoutes(route, pages)
		})
	}
}

// nestedUnder returns the panel's resources nested under parent.
func (p *Panel[U]) nestedUnder(parent AnyResource) []AnyResource {
	var children []AnyResource
	for _, resource := range p.resources {
		if parentOf(resource) == parent {
			children = append(children, resource)
		}
	}

	return children
}

// nestedPages returns what answers a nested resource's routes: its pages,
// bound to the parent record that the route's parent names.
func (p *Panel[U]) nestedPages(child AnyResource) func(r *web.Request) (*resourcePages[U], error) {
	return func(r *web.Request) (*resourcePages[U], error) {
		bound, err := child.(nestedResource).nestUnder(r, p.base(r), r.PathValue("parent"))
		if err != nil {
			return nil, err
		}

		return &resourcePages[U]{panel: p, resource: bound}, nil
	}
}

// nestedChild returns the resource nested under parent at slug, or nil.
func (p *Panel[U]) nestedChild(parent AnyResource, slug string) AnyResource {
	for _, child := range p.nestedUnder(parent) {
		if child.Labels().Slug == slug {
			return child
		}
	}

	return nil
}

// parentRecord returns a bound nested resource's parent resource, the
// parent record, its route key and the resource's own slug, whose list
// shows the parent record's sub-navigation, or a nil resource.
func (r *Resource[M, U]) parentRecord() (AnyResource, any, string, string) {
	if r.nested == nil || r.nested.key == "" {
		return nil, nil, "", ""
	}

	return r.nested.parent, r.nested.record, r.nested.key, r.nested.slug
}

func (pg *resourcePages[U]) resolve(r *web.Request) (*resourcePages[U], error) {
	if parentOf(pg.resource) == nil {
		return pg, nil
	}
	return pg.panel.nestedPages(pg.resource)(r)
}

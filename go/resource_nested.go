package halogen

import (
	"context"
	"fmt"
	"net/url"
	"reflect"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/routing"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

type nesting struct {
	parent       *resource
	relationship func(probe *bind.Probe) (bind.Relation, error)
	// title is a parent record's, and owner the value that the relationship's foreign key holds.
	title func(ctx context.Context, record any) (string, error)
	owner func(record any, column string) (any, error)
	// What Boot resolves.
	foreignKey string
	ownerKey   string
	field      []int
	// What a request binds, or Under, which names the parent's route key alone, or why it can't, unnamed.
	key     string
	record  any
	slug    string
	unnamed error
}

// managedBy narrows the records of owner's relation manager to those under a parent that the user reaches, as the nested
// resource's own pages do. The user is on owner's page, so owner is one whatever the parent resource's scope.
func (n *nesting) managedBy(owner any) (func(ctx context.Context, query rows.Rows) rows.Rows, error) {
	var own any
	if reflect.TypeOf(owner) == reflect.PointerTo(n.parent.modelType()) {
		var err error
		if own, err = n.owner(owner, n.ownerKey); err != nil {
			return nil, err
		}
	}

	return func(ctx context.Context, query rows.Rows) rows.Rows {
		parents := n.parent.scope(ctx).Select(n.ownerKey)
		if own == nil {
			return query.WhereIn(n.foreignKey, parents)
		}

		return query.WhereGroup(func(group rows.Rows) rows.Rows {
			return group.WhereIn(n.foreignKey, parents).OrWhere(n.foreignKey, "=", own)
		})
	}, nil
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
	r.engine.nested = &nesting{
		parent: parent.engine,
		relationship: resolvedOver(func(probe *bind.Probe, p *M) (bind.Relation, error) {
			return probe.Relation(relationship(p))
		}),
		title: parent.engine.recordTitle,
		owner: columnValue,
	}

	return r
}

func (r *resource) parent() *resource {
	if r.nested == nil {
		return nil
	}

	return r.nested.parent
}

func (r *resource) isNested() bool {
	return r.parent() != nil
}

func (r *resource) parentLabels() (Labels, bool) {
	if parent := r.parent(); parent != nil {
		return parent.Labels(), true
	}

	return Labels{}, false
}

func (r *resource) nestedProblems(probe *bind.Probe) []error {
	if r.parentBadge != nil && (r.nested == nil || r.parentType != r.nested.parent.modelType()) {
		return []error{fmt.Errorf("ParentNavigationBadgeFunc needs the model of its ParentResource")}
	}
	if r.nested == nil {
		return nil
	}
	if r.badge != nil {
		return []error{fmt.Errorf("a nested resource needs ParentNavigationBadgeFunc instead of NavigationBadgeFunc")}
	}
	if r.isSimple() {
		return []error{fmt.Errorf("a nested resource cannot be simple: remove one of the two")}
	}
	relation, err := r.nested.relationship(probe)
	if err != nil {
		return []error{callsite.Within("its ParentResource", err)}
	}
	if relation.Kind != "belongs_to" {
		return []error{fmt.Errorf("its ParentResource's relationship %s is %s: point it at the belongs-to relationship to the parent's model", relation.FieldName, relation.Kind)}
	}
	index := slices.IndexFunc(db.Fields(r.model.Type()), func(field db.Field) bool { return field.Column == relation.ForeignKey })
	if index < 0 {
		return []error{fmt.Errorf("its ParentResource's relationship %s holds its key in %s, which isn't a column of %s", relation.FieldName, relation.ForeignKey, r.model.Type().Name())}
	}
	r.nested.foreignKey, r.nested.ownerKey = relation.ForeignKey, relation.OwnerKey
	r.nested.field = db.Fields(r.model.Type())[index].Index

	return nil
}

func (p *panel) nestedProblems(resource *resource, owner string) []error {
	var problems []error
	parent, slug := resource.parent(), resource.Labels().Slug
	if !slices.Contains(p.resources, parent) {
		problems = append(problems, fmt.Errorf("halogen: %s nests under the %s resource, which the panel doesn't register: register it before", owner, parent.Labels().Slug))
	} else if parent.parent() != nil {
		problems = append(problems, fmt.Errorf("halogen: %s nests under the %s resource, which nests under another: nest it under a resource of the panel's own", owner, parent.Labels().Slug))
	}
	if names.IsRecordSegment(slug) {
		problems = append(problems, fmt.Errorf("halogen: %s has the slug %s, which a record's own path takes under its parent: give it another with Slug", owner, slug))
	}
	for _, other := range p.resources {
		if other != resource && other.parent() == parent && other.Labels().Slug == slug {
			problems = append(problems, fmt.Errorf("halogen: %s shares the slug %s with another resource nested under %s: give one another with Slug", owner, slug, parent.Labels().Slug))
			break
		}
	}

	return problems
}

func (r *resource) nestUnder(ctx context.Context, base, key string) (*resource, error) {
	parent := r.nested.parent
	record, err := parent.find(ctx, key)
	if err != nil {
		return nil, err
	}
	if err := parent.authorize(ctx, schema.RecordAbilityView, record); err != nil {
		return nil, err
	}
	if err := parent.outsideTrash(record); err != nil {
		return nil, err
	}
	title, err := r.nested.title(ctx, record)
	if err != nil {
		return nil, err
	}
	bound, err := r.boundUnder(record)
	if err != nil {
		return nil, err
	}
	labels := parent.Labels().In(ctx)
	path := labels.Slug + "/" + url.PathEscape(bound.nested.key)
	bound.resolved.declared.Breadcrumbs = []schema.Breadcrumb{{Title: labels.NavigationLabel, URL: new(base + "/" + labels.Slug)}}
	if title != "" {
		bound.resolved.declared.Breadcrumbs = append(bound.resolved.declared.Breadcrumbs, parent.recordCrumb(title, base+"/"+path))
	}
	if c := clusterOf(parent); c != nil {
		bound.resolved.declared.Breadcrumbs = append([]schema.Breadcrumb{c.crumb(ctx, base)}, bound.resolved.declared.Breadcrumbs...)
	}

	return bound, nil
}

// boundUnder is the resource under record, a parent record that its caller found and authorized: its records are
// record's alone, a create sets its foreign key, and its slug is its path under record, as meetups/6/agenda-items.
func (r *resource) boundUnder(record any) (*resource, error) {
	parent := r.nested.parent
	key, err := parent.routeKeyOf(record)
	if err != nil {
		return nil, err
	}
	owner, err := r.nested.owner(record, r.nested.ownerKey)
	if err != nil {
		return nil, err
	}
	bound := *r
	nested := *r.nested
	nested.key, nested.record, nested.slug = key, record, r.labels.Slug
	bound.nested = &nested
	foreignKey, field := r.nested.foreignKey, r.nested.field
	bound.relation = &relationBinding{
		related: func() rows.Rows { return r.model.Query().Where(foreignKey, "=", owner) },
		fill: func(record any) error {
			return setField(reflect.ValueOf(record).Elem().FieldByIndex(field), owner)
		},
	}
	bound.labels.Slug = parent.Labels().Slug + "/" + url.PathEscape(key) + "/" + r.labels.Slug
	bound.resolved.declared.Slug = bound.labels.Slug

	return &bound, nil
}

func (r *resource) nestedRoute() (string, string, bool, error) {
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
	return resourceShell[M, U](r.engine.under(parent, reflect.TypeFor[P]()))
}

func (r *resource) under(parent any, model reflect.Type) *resource {
	bound := *r
	if r.nested == nil {
		bound.nested = &nesting{unnamed: fmt.Errorf("halogen: the %s resource nests under no resource: drop Under", r.labels.Slug)}
		return &bound
	}
	nested := *r.nested
	bound.nested = &nested
	if !nested.isParent(model) {
		nested.unnamed = fmt.Errorf("halogen: the %s resource nests under the %s resource, whose records aren't %s", r.labels.Slug, nested.parent.Labels().Slug, model)
		return &bound
	}
	nested.key, nested.unnamed = "", nil
	key, err := nested.parent.routeKeyOf(parent)
	nested.key, nested.slug, nested.unnamed = key, r.labels.Slug, err

	return &bound
}

func (n *nesting) isParent(model reflect.Type) bool {
	return n.parent != nil && n.parent.modelType() == model
}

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

// The create and the View pages answer through the parent's record's routes, whose shape they share.
func (p *panel) nestedRoutes(route *routing.Router, parent *resource) {
	for _, child := range p.nestedUnder(parent) {
		slug := child.Labels().Slug
		pages := &resourcePages{panel: p, resource: child}
		route.Prefix("/{parent}/" + slug).Name(slug + ".").Middleware(p.resourceGate(child)).Group(func(route *routing.Router) {
			p.recordRoutes(route, pages)
		})
	}
}

func (p *panel) nestedUnder(parent *resource) []*resource {
	var children []*resource
	for _, resource := range p.resources {
		if resource.parent() == parent {
			children = append(children, resource)
		}
	}

	return children
}

func (p *panel) nestedPages(child *resource) func(r *web.Request) (*resourcePages, error) {
	return func(r *web.Request) (*resourcePages, error) {
		bound, err := child.nestUnder(r, p.base(r), r.PathValue("parent"))
		if err != nil {
			return nil, err
		}

		return &resourcePages{panel: p, resource: bound}, nil
	}
}

func (p *panel) nestedChild(parent *resource, slug string) *resource {
	for _, child := range p.nestedUnder(parent) {
		if child.Labels().Slug == slug {
			return child
		}
	}

	return nil
}

func (r *resource) parentRecord() (*resource, any, string, string) {
	if r.nested == nil || r.nested.key == "" {
		return nil, nil, "", ""
	}

	return r.nested.parent, r.nested.record, r.nested.key, r.nested.slug
}

func (pg *resourcePages) resolve(r *web.Request) (*resourcePages, error) {
	if pg.resource.parent() == nil {
		return pg, nil
	}
	return pg.panel.nestedPages(pg.resource)(r)
}

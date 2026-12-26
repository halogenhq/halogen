package halogen

import (
	"context"
	"fmt"
	"slices"
	"strings"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// Relation registers the manager on a page beside the owner's View page, at
// its relation's name in kebab-case, such as posts/12/post-tags. An owner that
// the manager's VisibleFunc hides it for has no such page.
func (s *SubNavigation[M, U]) Relation[R any](manager *RelationManager[M, R, U]) *SubNavigation[M, U] {
	s.engine.items = append(s.engine.items, subPage{relation: manager.engine})
	return s
}

// RelationURL returns the URL of the page that lists manager's relation for
// record, in the panel of the request on ctx, under its tenant:
//
//	customers.RelationURL(ctx, customer, OrdersManager())
//
// The resource's RecordSubNavigation adds the page, and a manager that it
// doesn't list is an error.
func (r *Resource[M, U]) RelationURL[R any](ctx context.Context, record *M, manager *RelationManager[M, R, U]) (string, error) {
	view, err := r.ViewURL(ctx, record)
	if err != nil {
		return "", err
	}

	return r.engine.relationURL(view, manager.engine)
}

// RelationURLIn returns the URL of that page in panel, which may be another
// than the request's on ctx.
func (r *Resource[M, U]) RelationURLIn[R any](ctx context.Context, panel *Panel[U], record *M, manager *RelationManager[M, R, U]) (string, error) {
	view, err := r.ViewURLIn(ctx, panel, record)
	if err != nil {
		return "", err
	}

	return r.engine.relationURL(view, manager.engine)
}

func (r *resource) relationURL(view string, manager *relationManager) (string, error) {
	// The manager may be built for this call alone, so its name comes from its field rather than from its boot.
	probe := bind.ProbeOfNew(manager.owner.New())
	relation, err := probe.Relation(manager.relation(probe.Value()))
	if err != nil {
		return "", err
	}
	for _, sub := range r.subPages() {
		if sub.relation != nil && sub.relation.name() == relation.Name {
			return view + "/" + relationSlug(relation.Name), nil
		}
	}

	return "", fmt.Errorf("halogen: the %s resource has no page for %s: list its manager in RecordSubNavigation", r.labels.Slug, relation.Name)
}

func (r *resource) withRelationPages(tabs []registeredManager) []registeredManager {
	managers := slices.Clip(tabs)
	for _, sub := range r.subPages() {
		if sub.relation != nil {
			managers = append(managers, registeredManager{manager: sub.relation})
		}
	}
	return managers
}

func (pg *resourcePages) relationPage(name string) *relationManager {
	for _, sub := range pg.resource.subPages() {
		if sub.relation != nil && (name == "" || sub.relation.name() == name) {
			return sub.relation
		}
	}
	return nil
}

func (pg *resourcePages) relationPageAt(slug string) *relationManager {
	for _, sub := range pg.resource.subPages() {
		if sub.relation != nil && relationSlug(sub.relation.name()) == slug {
			return sub.relation
		}
	}
	return nil
}

func relationSlug(relation string) string { return strings.ReplaceAll(relation, "_", "-") }

func (pg *resourcePages) relatedPage(r *web.Request, manager *relationManager, key string) *web.Response {
	r.SetPathValue("record", key)
	mp, err := pg.bindManagerNamed(r, manager.name(), recordView)
	if err != nil {
		return web.Fail(err)
	}
	tab := manager.tab(r.Context())
	frame, err := pg.recordFrame(r, mp.owner, key, relationSlug(tab.Name), tab.Label)
	if err != nil {
		return web.Fail(err)
	}
	owner, err := wire.Record(mp.owner)
	if err != nil {
		return web.Fail(err)
	}
	if err := pg.panel.enterRecord(r, schema.PageComponentResourcesRelated, pg.resource, mp.owner); err != nil {
		return web.Fail(err)
	}
	page := pages.ResourcesRelated{
		Title:               tab.Label,
		Record:              project(owner, pg.resource.namingColumns()),
		Relation:            tab,
		Breadcrumbs:         frame.breadcrumbs,
		SubNavigation:       frame.items,
		SubNavigationBadges: frame.badges,
		Resource:            pg.schemaProp(r),
		IconNodes:           icons.Prop(tab, frame.items),
	}
	return pages.Render(page, inertia.Props{managerPrefix + tab.Name: inertia.Lazy(func(context.Context) (schema.RelationManagerTable, error) {
		return mp.table(namespaced(r, tab.Name), recordEdit)
	})})
}

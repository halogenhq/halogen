package halogen

import (
	"context"
	"slices"
	"strings"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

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

package halogen

import (
	"context"
	"slices"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// Relation registers the manager on a page beside the owner's View page.
func (s *SubNavigation[M, U]) Relation[R any](manager *RelationManager[M, R, U]) *SubNavigation[M, U] {
	s.items = append(s.items, subPage[U]{relation: manager})
	return s
}

func (r *Resource[M, U]) withRelationPages(tabs []registeredManager) []registeredManager {
	managers := slices.Clip(tabs)
	for _, sub := range r.subPages() {
		if sub.relation != nil {
			managers = append(managers, registeredManager{manager: sub.relation})
		}
	}
	return managers
}

func (pg *resourcePages[U]) relationPage(name string) relationManaging {
	if nav, ok := pg.resource.(interface{ subPages() []subPage[U] }); ok {
		for _, sub := range nav.subPages() {
			if sub.relation != nil && (name == "" || sub.relation.name() == name) {
				return sub.relation
			}
		}
	}
	return nil
}

func (pg *resourcePages[U]) relatedPage(r *web.Request, manager relationManaging, key string) *web.Response {
	r.SetPathValue("record", key)
	mp, err := pg.bindManagerNamed(r, manager.name(), recordView)
	if err != nil {
		return web.Fail(err)
	}
	tab := manager.tab()
	frame, err := pg.recordFrame(r, mp.owner, key, tab.Name, tab.Label)
	if err != nil {
		return web.Fail(err)
	}
	resource, err := pg.schemaProp(r)
	if err != nil {
		return web.Fail(err)
	}
	owner, err := wireRecord(mp.owner)
	if err != nil {
		return web.Fail(err)
	}
	declared, err := pg.resource.Declared(r)
	if err != nil {
		return web.Fail(err)
	}
	columns := []string{declared.RecordRouteKeyName}
	if declared.RecordTitleAttribute != nil {
		columns = append(columns, *declared.RecordTitleAttribute)
	}
	page := pages.ResourcesRelated{
		Title:               tab.Label,
		Record:              project(owner, columns),
		Relation:            tab,
		Breadcrumbs:         frame.breadcrumbs,
		SubNavigation:       frame.items,
		SubNavigationBadges: frame.badges,
		Resource:            resource,
		ActionModal:         pg.actionModal(r, recordView),
	}
	return pages.Render(page, inertia.Props{managerPrefix + tab.Name: inertia.Lazy(func(context.Context) (schema.RelationManagerTable, error) {
		return mp.table(namespaced(r, tab.Name), recordEdit)
	})})
}

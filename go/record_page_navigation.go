package halogen

import (
	"errors"
	"fmt"
	"net/url"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// SubNavigation lists a record's pages, in order, which each of them shows
// above its content: its View page, its edit page, its record pages and
// the lists of the resources nested under it. Each item shows to the users
// who may open its page.
//
//	panels.NewSubNavigation[models.Meetup]().View().Edit().Resource(agendaItems)
type SubNavigation[M any, U auth.Authenticatable] struct {
	engine *subNavigation
}

type subNavigation struct{ items []subPage }

type subPage struct {
	key      string
	page     *recordPage
	relation *relationManager
	nested   *resource
}

// NewSubNavigation returns a sub-navigation of the records of the model M
// with no pages.
func (Typed[U]) NewSubNavigation[M any]() *SubNavigation[M, U] {
	return &SubNavigation[M, U]{&subNavigation{}}
}

// View lists the record's View page.
func (s *SubNavigation[M, U]) View() *SubNavigation[M, U] {
	s.engine.items = append(s.engine.items, subPage{key: "view"})

	return s
}

// Edit lists the record's edit page.
func (s *SubNavigation[M, U]) Edit() *SubNavigation[M, U] {
	s.engine.items = append(s.engine.items, subPage{key: "edit"})

	return s
}

// Page lists the record page page, at its slug under the record, which
// registers it.
func (s *SubNavigation[M, U]) Page[D any](page *RecordPage[D, M, U]) *SubNavigation[M, U] {
	s.engine.items = append(s.engine.items, subPage{key: page.engine.slug, page: page.engine})

	return s
}

// Resource lists the list of nested, a resource nested under the record's
// resource, at its slug under the record, as meetups/6/agenda-items.
func (s *SubNavigation[M, U]) Resource(nested PanelResource[U]) *SubNavigation[M, U] {
	s.engine.items = append(s.engine.items, subPage{nested: nested.panelResource(nil)})

	return s
}

// RecordSubNavigation sets the pages that each of the resource's records
// lists above its content: its View and edit pages, its record pages and
// its nested resources' lists, in the sub-navigation's order.
func (r *Resource[M, U]) RecordSubNavigation(navigation *SubNavigation[M, U]) *Resource[M, U] {
	r.engine.subNavigation = navigation.engine

	return r
}

func (r *resource) recordPages() []*recordPage {
	if r.subNavigation == nil {
		return nil
	}
	var pages []*recordPage
	for _, item := range r.subNavigation.items {
		if item.page != nil {
			pages = append(pages, item.page)
		}
	}

	return pages
}

func (r *resource) subPages() []subPage {
	if r.subNavigation == nil {
		return nil
	}

	return r.subNavigation.items
}

func (r *resource) subNavigationProblems() []error {
	var problems, seen []string
	var errs []error
	for _, item := range r.subPages() {
		key := item.key
		switch {
		case item.relation != nil:
			if err := item.relation.resolve(); err != nil {
				errs = append(errs, err)
				continue
			}
			key = relationSlug(item.relation.name())
			if names.IsRecordSegment(key) {
				problems = append(problems, fmt.Sprintf("its relation page %s takes one of the record's own routes: show it with RelationManagers instead", key))
			}
		case item.page != nil:
			if err := item.page.bootFor(); err != nil {
				errs = append(errs, err)
			}
		case item.nested != nil:
			key = item.nested.Labels().Slug
			if item.nested.parent() != r {
				problems = append(problems, fmt.Sprintf("its sub-navigation lists the %s resource, which doesn't nest under it: nest it with ParentResource", key))
			}
		}
		if slices.Contains(seen, key) {
			problems = append(problems, fmt.Sprintf("its sub-navigation lists %s twice: keep one", key))
		}
		seen = append(seen, key)
	}
	for _, problem := range problems {
		errs = append(errs, errors.New(problem))
	}

	return errs
}

func (pg *resourcePages) recordSubNavigation(r *web.Request, record any, key, active string) ([]schema.SubNavigationItem, error) {
	base := pg.panel.base(r) + "/" + pg.resource.Labels().Slug + "/" + url.PathEscape(key)
	can := func(ability schema.RecordAbility) (bool, error) {
		return isAllowed(pg.authorize(r, ability, record))
	}
	opensUnder := func() (bool, error) {
		if pg.resource.isTrashed(record) {
			return false, nil
		}
		return can(schema.RecordAbilityView)
	}
	var items []schema.SubNavigationItem
	for _, sub := range pg.resource.subPages() {
		var item schema.SubNavigationItem
		var allowed bool
		var err error
		switch {
		case sub.key == "view":
			allowed, err = isAllowed(pg.authorizeViewPage(r, record))
			item = schema.SubNavigationItem{Label: pg.panel.trans(r, "resources.pages.view.breadcrumb", nil), Icon: schema.IconEye, URL: base}
		case sub.key == "edit":
			if pg.resource.hasEditPage() {
				allowed, err = can(schema.RecordAbilityUpdate)
			}
			item = schema.SubNavigationItem{Label: pg.panel.trans(r, "resources.pages.edit.breadcrumb", nil), Icon: schema.IconPencil, URL: base + "/edit"}
		case sub.relation != nil:
			tab := sub.relation.tab(r.Context())
			sub.key = relationSlug(tab.Name)
			if allowed, err = can(schema.RecordAbilityView); allowed && err == nil {
				related, ok := pg.panel.resourceOf(sub.relation.relatedModel())
				allowed = ok && sub.relation.isVisibleFor(r, record)
				if allowed {
					allowed, err = isAllowed(related.authorizeViewAny(r))
				}
			}
			item = schema.SubNavigationItem{Label: tab.Label, Icon: tab.Icon, URL: base + "/" + sub.key}
		case sub.page != nil:
			if allowed, err = opensUnder(); allowed && err == nil {
				allowed, err = sub.page.allowsOn(r, record)
			}
			item = schema.SubNavigationItem{Label: sub.page.navigationLabel(r), Icon: sub.page.navigation.icon, URL: base + "/" + sub.key}
		case sub.nested != nil:
			sub.key = sub.nested.Labels().Slug
			if allowed, err = opensUnder(); allowed && err == nil {
				allowed, err = isAllowed(sub.nested.authorizeViewAny(r))
			}
			item = schema.SubNavigationItem{Label: sub.nested.Labels().In(r).NavigationLabel, Icon: sub.nested.navigationItem(r, "").Icon, URL: base + "/" + sub.key}
		}
		if err != nil {
			return nil, err
		}
		if !allowed {
			continue
		}
		if sub.key == active {
			item.IsActive = new(true)
		}
		items = append(items, item)
	}

	return items, nil
}

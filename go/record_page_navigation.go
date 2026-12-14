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
//	halogen.NewSubNavigation[models.Meetup, models.User]().View().Edit().Resource(agendaItems)
type SubNavigation[M any, U auth.Authenticatable] struct {
	items []subPage[U]
}

// subPage is an item of a record's sub-navigation: the View page, the edit
// page, a record page or a nested resource's list.
type subPage[U auth.Authenticatable] struct {
	key      string
	page     anyRecordPage[U]
	relation relationManaging
	nested   AnyResource
}

// NewSubNavigation returns a sub-navigation of the records of the model M
// with no pages.
func NewSubNavigation[M any, U auth.Authenticatable]() *SubNavigation[M, U] {
	return &SubNavigation[M, U]{}
}

// View lists the record's View page.
func (s *SubNavigation[M, U]) View() *SubNavigation[M, U] {
	s.items = append(s.items, subPage[U]{key: "view"})

	return s
}

// Edit lists the record's edit page.
func (s *SubNavigation[M, U]) Edit() *SubNavigation[M, U] {
	s.items = append(s.items, subPage[U]{key: "edit"})

	return s
}

// Page lists the record page page, at its slug under the record, which
// registers it.
func (s *SubNavigation[M, U]) Page[D any](page *RecordPage[D, M, U]) *SubNavigation[M, U] {
	s.items = append(s.items, subPage[U]{key: page.pageSlug(), page: page})

	return s
}

// Resource lists the list of nested, a resource nested under the record's
// resource, at its slug under the record, as meetups/6/agenda-items.
func (s *SubNavigation[M, U]) Resource(nested AnyResource) *SubNavigation[M, U] {
	s.items = append(s.items, subPage[U]{nested: nested})

	return s
}

// RecordSubNavigation sets the pages that each of the resource's records
// lists above its content: its View and edit pages, its record pages and
// its nested resources' lists, in the sub-navigation's order.
func (r *Resource[M, U]) RecordSubNavigation(navigation *SubNavigation[M, U]) *Resource[M, U] {
	r.subNavigation = navigation

	return r
}

// recordPages returns the record pages that the resource's sub-navigation
// lists.
func (r *Resource[M, U]) recordPages() []anyRecordPage[U] {
	if r.subNavigation == nil {
		return nil
	}
	var pages []anyRecordPage[U]
	for _, item := range r.subNavigation.items {
		if item.page != nil {
			pages = append(pages, item.page)
		}
	}

	return pages
}

// subPages returns the items of the resource's record sub-navigation.
func (r *Resource[M, U]) subPages() []subPage[U] {
	if r.subNavigation == nil {
		return nil
	}

	return r.subNavigation.items
}

// subNavigationProblems returns what keeps the resource's sub-navigation
// from booting: a page listed twice, a record page's own problems, and a
// resource that doesn't nest under it.
func (r *Resource[M, U]) subNavigationProblems() []error {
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
			key = item.relation.name()
			if names.IsRecordSegment(key) {
				problems = append(problems, "its relation page uses a reserved slug: "+key)
			}
		case item.page != nil:
			if err := item.page.bootFor(); err != nil {
				errs = append(errs, err)
			}
		case item.nested != nil:
			key = item.nested.Labels().Slug
			if parentOf(item.nested) != AnyResource(r) {
				problems = append(problems, fmt.Sprintf("its sub-navigation lists the %s resource, which doesn't nest under it: nest it with ParentResource", key))
			}
		}
		if slices.Contains(seen, key) {
			problems = append(problems, fmt.Sprintf("its sub-navigation lists %s twice", key))
		}
		seen = append(seen, key)
	}
	for _, problem := range problems {
		errs = append(errs, errors.New(problem))
	}

	return errs
}

// recordSubNavigation returns the items of the resource's sub-navigation on
// record, whose route key is key, that the user may open, with the page at
// active, view, edit, a record page's slug or a nested resource's, marked.
func (pg *resourcePages[U]) recordSubNavigation(r *web.Request, record any, key, active string) ([]schema.SubNavigationItem, error) {
	navigated, ok := pg.resource.(interface{ subPages() []subPage[U] })
	if !ok {
		return nil, nil
	}
	base := pg.panel.base(r) + "/" + pg.resource.Labels().Slug + "/" + url.PathEscape(key)
	can := func(ability schema.RecordAbility) (bool, error) {
		return isAllowed(pg.resource.Authorize(r, ability, record))
	}
	var items []schema.SubNavigationItem
	for _, sub := range navigated.subPages() {
		var item schema.SubNavigationItem
		var allowed bool
		var err error
		switch {
		case sub.key == "view":
			allowed, err = can(schema.RecordAbilityView)
			item = schema.SubNavigationItem{Label: pg.panel.trans(r, "resources.pages.view.breadcrumb", nil), Icon: "eye", URL: base}
		case sub.key == "edit":
			allowed, err = can(schema.RecordAbilityUpdate)
			item = schema.SubNavigationItem{Label: pg.panel.trans(r, "resources.pages.edit.breadcrumb", nil), Icon: "pencil", URL: base + "/edit"}
		case sub.relation != nil:
			tab := sub.relation.tab()
			sub.key = tab.Name
			if allowed, err = can(schema.RecordAbilityView); allowed && err == nil {
				related, ok := pg.panel.resourceOf(sub.relation.relatedModel())
				allowed = ok && sub.relation.isVisibleFor(record)
				if allowed {
					allowed, err = isAllowed(related.AuthorizeViewAny(r))
				}
			}
			item = schema.SubNavigationItem{Label: tab.Label, Icon: tab.Icon, URL: base + "/" + tab.Name}
		case sub.page != nil:
			if allowed, err = can(schema.RecordAbilityView); allowed && err == nil {
				allowed, err = sub.page.allowsOn(r, record)
			}
			item = schema.SubNavigationItem{Label: sub.page.navigationLabel(r), Icon: sub.page.pageIcon(), URL: base + "/" + sub.key}
		case sub.nested != nil:
			sub.key = sub.nested.Labels().Slug
			if allowed, err = can(schema.RecordAbilityView); allowed && err == nil {
				allowed, err = isAllowed(sub.nested.AuthorizeViewAny(r))
			}
			item = schema.SubNavigationItem{Label: sub.nested.Labels().In(r).NavigationLabel, Icon: sub.nested.NavigationItem(r, "").Icon, URL: base + "/" + sub.key}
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

package halogen

import (
	"context"
	"net/url"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

const (
	// The parameter of a record page that holds the query string of the list that it was opened from.
	listParameter = "list"
	// The parameter of that query string that names the lens whose list it is.
	lensParameter = "lens"
)

func (r *resource) hasRecordNavigation() bool {
	return !r.pages.withoutRecordNavigation && !r.isStored()
}

// The neighbours of the page's record in the list that the page was opened from, whose pages opens lets the user open.
// The page asks for them after it shows, and one that was opened from elsewhere has none.
func (pg *resourcePages) recordNavigationProp(r *web.Request, record any, opens func(r *web.Request, record any) error) *inertia.Prop {
	query := r.URL.Query()
	if !pg.resource.hasRecordNavigation() || !query.Has(listParameter) {
		return nil
	}

	return inertia.Optional(func(context.Context) (*schema.RecordNavigation, error) {
		return pg.neighbours(r, record, query.Get(listParameter), opens)
	})
}

// The query is the browser's, so it passes through what the list reads its own address with.
func (pg *resourcePages) neighbours(r *web.Request, record any, queryString string, opens func(r *web.Request, record any) error) (*schema.RecordNavigation, error) {
	resource := pg.resource
	if parameters, _ := url.ParseQuery(queryString); parameters.Has(lensParameter) {
		if resource = resource.lensNamed(parameters.Get(lensParameter)); resource == nil {
			return nil, nil
		}
	}
	if allowed, err := isAllowed(resource.authorizeViewAny(r)); err != nil || !allowed {
		return nil, err
	}
	// The list shows its own content locale, whichever the record's page does.
	r = r.WithContext(pg.panel.forms(r, queryString))
	seen, err := resource.tableFor(r)
	if err != nil {
		return nil, err
	}
	query := seen.sorted(pg.panel.accounts.GuestQuery(r, queryOf(r, queryString, resource.listIn(r)), seen.settings))
	scoped, err := resource.onLayout(r, resource.listScope(r, query), seen.list, query)
	if err != nil {
		return nil, err
	}
	listing, err := bind.List(r, scoped, seen.list, query, resource.resolved.keyColumn, resource.aggregateQueries(r, seen.list.Aggregates))
	if err != nil {
		return nil, err
	}
	key, err := resource.recordKeyOf(record)
	if err != nil {
		return nil, err
	}
	navigation, err := bind.Neighbours{
		Listing: listing,
		Table:   seen.list,
		Reached: resource.includingTrash(r),
		RouteKey: func(_ context.Context, record any) (string, error) {
			if allowed, err := isAllowed(opens(r, record)); err != nil || !allowed {
				return "", err
			}
			return resource.routeKeyOf(record)
		},
	}.Of(r, key)

	return &navigation, err
}

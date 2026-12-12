package halogen

import (
	"context"
	"net/url"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/schema"
)

// ParentNavigationBadgeFunc counts a nested resource's records for its parent item.
func (r *Resource[M, U]) ParentNavigationBadgeFunc[P any](badge func(context.Context, *U, *P) (*schema.NavigationBadge, error)) *Resource[M, U] {
	r.parentType = reflect.TypeFor[P]()
	r.parentBadge = func(ctx context.Context, parent any) (*schema.NavigationBadge, error) {
		return badge(ctx, auth.User[U](ctx), parent.(*P))
	}
	return r
}

func (r *Resource[M, U]) parentBadgeFunc() func(context.Context, any) (*schema.NavigationBadge, error) {
	return r.parentBadge
}

func (pg *resourcePages[U]) recordNavigation(r *web.Request, record any, key, active string, lazy inertia.Props) ([]schema.SubNavigationItem, error) {
	items, err := pg.recordSubNavigation(r, record, key, active)
	if err == nil {
		pg.deferParentBadges(r, record, key, items, lazy)
	}
	return items, err
}

func (pg *resourcePages[U]) deferParentBadges(r *web.Request, record any, key string, items []schema.SubNavigationItem, lazy inertia.Props) {
	base := pg.panel.base(r) + "/" + pg.resource.Labels().Slug + "/" + url.PathEscape(key) + "/"
	var badges []subNavigationItem
	for _, child := range pg.panel.nestedUnder(pg.resource) {
		source, ok := child.(interface {
			parentBadgeFunc() func(context.Context, any) (*schema.NavigationBadge, error)
		})
		if !ok || source.parentBadgeFunc() == nil {
			continue
		}
		at := slices.IndexFunc(items, func(item schema.SubNavigationItem) bool { return item.URL == base+child.Labels().Slug })
		if at < 0 {
			continue
		}
		badges = append(badges, subNavigationItem{item: items[at], badge: func(ctx context.Context) (*schema.NavigationBadge, error) {
			return source.parentBadgeFunc()(ctx, record)
		}})
	}
	if len(badges) > 0 {
		lazy["subNavigationBadges"] = inertia.Defer(func(ctx context.Context) (map[string]schema.NavigationBadge, error) {
			return subNavigationBadges(ctx, badges)
		})
	}
}

package halogen

import (
	"context"
	"net/url"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// ParentNavigationBadgeFunc counts a nested resource's records for its parent item.
func (r *Resource[M, U]) ParentNavigationBadgeFunc[P any](badge func(context.Context, *U, *P) (*schema.NavigationBadge, error)) *Resource[M, U] {
	r.engine.parentType = reflect.TypeFor[P]()
	r.engine.parentBadge = func(ctx context.Context, parent any) (*schema.NavigationBadge, error) {
		return badge(ctx, auth.User[U](ctx), rows.As[P](parent))
	}
	return r
}

func (r *resource) parentBadgeFunc() func(context.Context, any) (*schema.NavigationBadge, error) {
	return r.parentBadge
}

func (pg *resourcePages) recordNavigation(r *web.Request, record any, key, active string) ([]schema.SubNavigationItem, *inertia.Prop, error) {
	items, err := pg.recordSubNavigation(r, record, key, active)
	if err != nil {
		return nil, nil, err
	}
	badges, err := pg.deferParentBadges(r, record, key, items)

	return items, badges, err
}

func (pg *resourcePages) deferParentBadges(r *web.Request, record any, key string, items []schema.SubNavigationItem) (*inertia.Prop, error) {
	path := pg.resource.Labels().Slug + "/" + url.PathEscape(key) + "/"
	base := pg.panel.base(r) + "/" + path
	var badges []subNavigationItem
	var listeners []liveListener
	for _, child := range pg.panel.nestedUnder(pg.resource) {
		badge := child.parentBadgeFunc()
		if badge == nil {
			continue
		}
		at := slices.IndexFunc(items, func(item schema.SubNavigationItem) bool { return item.URL == base+child.Labels().Slug })
		if at < 0 {
			continue
		}
		badges = append(badges, subNavigationItem{item: items[at], badge: func(ctx context.Context) (*schema.NavigationBadge, error) {
			return badge(ctx, record)
		}})
		if pg.panel.broadcasting.isConnected() {
			allowed, err := isAllowed(child.authorizeViewAny(r))
			if err != nil {
				return nil, err
			}
			if allowed {
				listeners = append(listeners, pg.panel.listenersAt(r, child, path+child.Labels().Slug)...)
			}
		}
	}
	if len(badges) == 0 {
		return nil, nil
	}
	prop := inertia.Defer(func(ctx context.Context) (map[string]schema.NavigationBadge, error) {
		return subNavigationBadges(ctx, badges), nil
	})
	if len(listeners) > 0 {
		prop = live(prop, listeners)
	}

	return prop, nil
}

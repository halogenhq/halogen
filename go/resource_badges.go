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

// recordNavigation returns record's sub-navigation at active, and the prop
// of its badges, or nil.
func (pg *resourcePages[U]) recordNavigation(r *web.Request, record any, key, active string) ([]schema.SubNavigationItem, *inertia.Prop, error) {
	items, err := pg.recordSubNavigation(r, record, key, active)
	if err != nil {
		return nil, nil, err
	}
	badges, err := pg.deferParentBadges(r, record, key, items)

	return items, badges, err
}

// deferParentBadges returns the badges of record's sub-navigation that its
// nested resources count, by the items' URLs, as the deferred
// subNavigationBadges, which the page loads after it shows, or nil when no
// item counts. In a panel that broadcasts, a write of the nested records
// under record, which arrives on the channel of the nested resource at its
// path under the record, reloads them for a user who may list them.
func (pg *resourcePages[U]) deferParentBadges(r *web.Request, record any, key string, items []schema.SubNavigationItem) (*inertia.Prop, error) {
	path := pg.resource.Labels().Slug + "/" + url.PathEscape(key) + "/"
	base := pg.panel.base(r) + "/" + path
	var badges []subNavigationItem
	var listeners []liveListener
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
		if pg.panel.broadcasting.isConnected() {
			allowed, err := isAllowed(child.AuthorizeViewAny(r))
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
		return subNavigationBadges(ctx, badges)
	})
	if len(listeners) > 0 {
		prop = live(prop, listeners)
	}

	return prop, nil
}

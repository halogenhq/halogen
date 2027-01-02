package halogen

import (
	"context"
	"errors"
	"fmt"

	"go.laravel.com/auth"
	"go.laravel.com/urls"

	"halogenhq.dev/halogen/form"
)

// A panel with tenants answers under a tenant alone, so a request of another panel gets an error.
func (p *panel) urlIn(ctx context.Context, slug, verb string, params ...any) (string, error) {
	return p.routeIn(ctx, dotted(slug)+"."+verb, params...)
}

func (p *panel) routeIn(ctx context.Context, name string, params ...any) (string, error) {
	if ctx.Value(panelKey{}) == p {
		return urls.Route(ctx, "halogen."+p.id+"."+name, routeParams(ctx, params...)...)
	}
	if p.tenancy != nil {
		return "", fmt.Errorf("halogen: the %s panel's %s is under a tenant, which a request of another panel names none of: link to it from a request of the %s panel", p.id, name, p.id)
	}

	return urls.Route(ctx, "halogen."+p.id+"."+name, params...)
}

// IndexURLIn returns the URL of the resource's list in panel, which may be
// another than the request's on ctx, as a writer's link from the portal to
// the post's list in the newsroom.
func (r *Resource[M, U]) IndexURLIn(ctx context.Context, panel *Panel[U]) (string, error) {
	return pageURLIn(ctx, panel.engine, r.engine, "index", "")
}

// CreateURLIn returns the URL of the resource's create page in panel, which
// may be another than the request's on ctx, whose form starts with the
// values that fill sets, as CreateURL's.
func (r *Resource[M, U]) CreateURLIn(ctx context.Context, panel *Panel[U], fill ...func(data *form.FormData[M])) (string, error) {
	location, err := pageURLIn(ctx, panel.engine, r.engine, "create", "")
	if err != nil {
		return "", err
	}

	return r.engine.filled(location, fillOver(fill))
}

// EditURLIn returns the URL of record's edit page in panel, which may be
// another than the request's on ctx.
func (r *Resource[M, U]) EditURLIn(ctx context.Context, panel *Panel[U], record *M) (string, error) {
	if r.engine.pages.withoutEdit {
		return "", fmt.Errorf("halogen: the %s resource has no edit page, which WithoutEditPage leaves out", r.engine.labels.Slug)
	}
	key, err := r.engine.bootedKey(record)
	if err != nil {
		return "", err
	}

	return pageURLIn(ctx, panel.engine, r.engine, "edit", key)
}

// ViewURLIn returns the URL of record's View page in panel, which may be
// another than the request's on ctx.
func (r *Resource[M, U]) ViewURLIn(ctx context.Context, panel *Panel[U], record *M) (string, error) {
	key, err := r.engine.bootedKey(record)
	if err != nil {
		return "", err
	}

	return pageURLIn(ctx, panel.engine, r.engine, "show", key)
}

func pageURLIn(ctx context.Context, panel *panel, resource *resource, verb, key string) (string, error) {
	return resourcePageURL(func(slug, verb string, params ...any) (string, error) {
		return panel.urlIn(ctx, slug, verb, params...)
	}, resource, verb, key)
}

// URL returns the URL of the page in the panel of the request on ctx, under
// its tenant.
func (pg *Page[D, U]) URL(ctx context.Context) (string, error) {
	return panelURL(ctx, pg.engine.path(), "show")
}

// URLIn returns the URL of the page in panel, which may be another than the
// request's on ctx.
func (pg *Page[D, U]) URLIn(ctx context.Context, panel *Panel[U]) (string, error) {
	if pg.engine == panel.engine.tenantOptions.registration && panel.engine.tenancy != nil {
		// The page that registers a tenant is under none.
		return urls.Route(ctx, panel.engine.routeName(pg.engine.path(), "show"))
	}

	return panel.engine.urlIn(ctx, pg.engine.path(), "show")
}

// URL returns the URL of the dashboard in the panel of the request on ctx,
// under its tenant.
func (d *Dashboard[U, F]) URL(ctx context.Context) (string, error) {
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok {
		return "", errors.New("halogen: a URL of the panel is in the panel of the request it serves, and the context carries none")
	}

	return d.engine.routeIn(ctx, panel)
}

// URLIn returns the URL of the dashboard in panel, which may be another
// than the request's on ctx.
func (d *Dashboard[U, F]) URLIn(ctx context.Context, panel *Panel[U]) (string, error) {
	return d.engine.routeIn(ctx, panel.engine)
}

func (d *dashboard) routeIn(ctx context.Context, p *panel) (string, error) {
	if d.isHome() {
		return p.routeIn(ctx, "dashboard")
	}

	return p.routeIn(ctx, "dashboards."+d.slug)
}

// PageURLIn returns the URL of page, a custom page that panel registers,
// in panel, which may be another than the request's on ctx. params are the
// names and the values that the page's address holds, as PageURL's.
func PageURLIn[U auth.Authenticatable, P, Q any](ctx context.Context, panel *Panel[U], page CustomPageDefinition[U, P, Q], params ...any) (string, error) {
	return panel.engine.urlIn(ctx, panel.engine.customPagePath(page.Slug()), "show", params...)
}

// ActivityURLIn returns the URL of panel's Activity page, which may be
// another than the request's on ctx, filtered by actors as ActivityURL's.
func ActivityURLIn[U auth.Authenticatable](ctx context.Context, panel *Panel[U], actors ...auth.Authenticatable) (string, error) {
	location, err := panel.engine.urlIn(ctx, activitySlug, "index")

	return withActors(location, actors), err
}

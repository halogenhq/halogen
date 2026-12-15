package halogen

import (
	"context"
	"fmt"
	"net/http"
	"reflect"

	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/tenant"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/schema"
)

// TenantMenuItems adds items to the tenant menu at the top of the sidebar,
// below the user's other tenants, as Filament's tenantMenuItems: links, and
// actions of navigation.NewActionMenuItem, which run for the user at
// {panel}/{tenant}/tenant-menu/actions/{name}, under the tenant:
//
//	panel.TenantMenuItems(navigation.NewMenuItem[models.User]("Style guide").URL("/style-guide").Icon(schema.IconBookOpen))
//
// The panel fails to boot when a link has no URL, or two actions share a
// name.
func (p *Panel[U]) TenantMenuItems(items ...*navigation.MenuItem[U]) *Panel[U] {
	p.tenantOptions.menuItems = append(p.tenantOptions.menuItems, items...)

	return p
}

// WithoutTenantSwitcher leaves the user's other tenants out of the tenant
// menu, which keeps its items, as Filament's tenantSwitcher(false).
func (p *Panel[U]) WithoutTenantSwitcher() *Panel[U] {
	p.tenantOptions.withoutSwitcher = true

	return p
}

// WithoutTenantMenu leaves out the tenant menu, its switcher and its items
// with it, as Filament's tenantMenu(false).
func (p *Panel[U]) WithoutTenantMenu() *Panel[U] {
	p.tenantOptions.withoutMenu = true

	return p
}

// bindTenantMenu checks the tenant menu's items and binds their actions,
// refusing an item without a label or a URL, an action that the menu can't
// run and two actions of one name, whose runs one endpoint would take.
func (p *Panel[U]) bindTenantMenu() []error {
	var problems []error
	p.tenantOptions.menuActions = map[*navigation.MenuItem[U]]*bind.Action{}
	names := map[string]bool{}
	for _, item := range p.tenantOptions.menuItems {
		if err := item.Problem(); err != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's tenant menu: %w", p.id, err))
			continue
		}
		if item.Action() == nil {
			continue
		}
		action, err := item.Action().BindMenuAction(bind.ActionTarget{User: reflect.TypeFor[U]()})
		if err != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's tenant menu: %w", p.id, err))
			continue
		}
		if names[action.Schema.Name] {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's tenant menu has the action %s twice: show it once", p.id, action.Schema.Name))
			continue
		}
		names[action.Schema.Name] = true
		p.tenantOptions.menuActions[item] = action
	}

	return problems
}

// shareTenant adds the request's tenant to panel, the shared panel prop,
// as member, a user whom the panel lets in, or nil, sees it, which heads the
// tenant menu, and to props the optional prop tenants, the member's other
// tenants, which the tenant menu asks for as it opens. Inertia shares the
// props before the tenant's route identifies the tenant, so each reads it
// when the page renders.
func (p *Panel[U]) shareTenant(r *web.Request, panel, props inertia.Props, member *U) {
	if p.tenancy == nil {
		return
	}
	panel["tenant"] = inertia.Lazy(func(ctx context.Context) (*schema.PanelTenant, error) {
		current, ok := tenantOf(ctx)
		if member == nil || !ok {
			return nil, nil
		}
		return p.panelTenant(ctx, current)
	})
	if member == nil || r.PathValue("tenant") == "" || p.tenantOptions.withoutMenu || p.tenantOptions.withoutSwitcher {
		return
	}
	switchPath := tenant.SwitchPath(r.Route().URI, r.URL.Path, p.path, p.tenantOptions.domain != "")
	props["tenants"] = inertia.Optional(func(ctx context.Context) ([]schema.TenantItem, error) {
		return p.otherTenants(ctx, member, switchPath)
	})
}

// panelTenant returns current, the request's tenant, as the user on ctx
// sees it: its name, avatar, label and home, and unless the panel is
// WithoutTenantMenu, its menu.
func (p *Panel[U]) panelTenant(ctx context.Context, current tenant.Current) (*schema.PanelTenant, error) {
	home, err := p.tenantURL(ctx, current.Segment, "")
	if err != nil {
		return nil, err
	}
	shown := &schema.PanelTenant{Name: current.Name, AvatarURL: current.AvatarURL, Label: current.Label, URL: home}
	if p.tenantOptions.withoutMenu {
		return shown, nil
	}
	menu, err := p.tenantMenu(ctx, current)
	if err != nil {
		return nil, err
	}
	shown.Menu = &menu

	return shown, nil
}

// tenantMenu returns the tenant menu as the user on ctx sees it under
// current: the items that they may see, the link to the tenant's billing
// with a billing provider, and the links to the tenant's profile and to
// the page that registers a tenant when its ability lets them open it. The
// registration answers outside any tenant, on the panel's own host.
func (p *Panel[U]) tenantMenu(ctx context.Context, current tenant.Current) (schema.TenantMenu, error) {
	var menu schema.TenantMenu
	if p.tenantOptions.withoutSwitcher {
		menu.WithoutSwitcher = new(true)
	}
	for _, item := range p.tenantOptions.menuItems {
		shown, ok, err := resolveMenuItem(ctx, item, p.tenantOptions.menuActions[item])
		if err != nil {
			return schema.TenantMenu{}, err
		}
		if ok {
			menu.Items = append(menu.Items, shown)
		}
	}
	link := func(page PanelPage[U], url func() (string, error)) (*schema.MenuItem, error) {
		if page == nil {
			return nil, nil
		}
		allowed, err := isAllowed(page.allows(ctx))
		if err != nil || !allowed {
			return nil, err
		}
		to, err := url()
		if err != nil {
			return nil, err
		}
		return &schema.MenuItem{Label: page.pageTitle(ctx), URL: &to, Icon: page.pageIcon()}, nil
	}
	var err error
	if menu.Profile, err = link(p.tenantOptions.profile, func() (string, error) {
		return p.tenantURL(ctx, current.Segment, "/"+p.tenantOptions.profile.pageSlug())
	}); err != nil {
		return schema.TenantMenu{}, err
	}
	if p.tenantOptions.billing != nil {
		billing, err := p.tenantURL(ctx, current.Segment, "/"+p.billingSlug())
		if err != nil {
			return schema.TenantMenu{}, err
		}
		menu.Billing = &schema.MenuItem{Label: p.trans(ctx, "tenancy.menu.billing", nil), URL: &billing, Icon: schema.IconCreditCard}
	}
	if menu.Registration, err = link(p.tenantOptions.registration, func() (string, error) {
		return p.ownURL(ctx, p.path+"/"+p.tenantOptions.registration.pageSlug()), nil
	}); err != nil {
		return schema.TenantMenu{}, err
	}

	return menu, nil
}

// tenantURL returns the absolute URL of path under the tenant whose segment
// is segment: {panel}/{tenant}{path} after the route prefix, or on the
// tenant's host with a tenant domain, which has none for a segment that
// isn't one label of a host.
func (p *Panel[U]) tenantURL(ctx context.Context, segment, path string) (string, error) {
	home, err := urls.Route(ctx, "halogen."+p.id+".dashboard", "tenant", segment)
	if err != nil {
		return "", err
	}

	return home + path, nil
}

// otherTenants returns user's tenants other than the request's, each
// leading to switchPath under it: the page that the user is on, without its
// record. A tenant whose segment can't be a label of its host is left out.
func (p *Panel[U]) otherTenants(ctx context.Context, user *U, switchPath string) ([]schema.TenantItem, error) {
	memberships, err := p.tenancy.memberships(ctx, user)
	if err != nil {
		return nil, err
	}
	current, _ := tenantOf(ctx)
	items := []schema.TenantItem{}
	for _, membership := range memberships {
		if membership.Segment == current.Segment {
			continue
		}
		if p.tenantOptions.domain != "" && !tenant.IsHostLabel(membership.Segment) {
			continue
		}
		url, err := p.tenantURL(ctx, membership.Segment, switchPath)
		if err != nil {
			return nil, err
		}
		items = append(items, schema.TenantItem{Name: membership.Name, AvatarURL: membership.AvatarURL, URL: url})
	}

	return items, nil
}

// tenantMenuRoute registers the endpoint that runs the tenant menu's
// actions, POST tenant-menu/actions/{action}, under route, a tenant's.
func (p *Panel[U]) tenantMenuRoute(route *routing.Router) {
	route.Post("/tenant-menu/actions/{action}", p.runTenantMenuAction).Name("tenant-menu.actions").
		Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
}

// runTenantMenuAction runs an action of the tenant menu, POST
// {panel}/{tenant}/tenant-menu/actions/{action}, for the logged-in user
// under the request's tenant, as an action of the user menu runs: an
// unknown action, and one of a panel WithoutTenantMenu, is a 404.
func (p *Panel[U]) runTenantMenuAction(r *web.Request) *web.Response {
	name := r.PathValue("action")
	for _, action := range p.tenantOptions.menuActions {
		if action.Schema.Name == name && !p.tenantOptions.withoutMenu {
			return p.runMenuAction(r, action, "tenant-menu|"+name)
		}
	}

	return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
}

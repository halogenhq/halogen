package halogen

import (
	"context"
	"fmt"
	"net/http"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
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
	for _, item := range items {
		p.engine.tenantOptions.menuItems = append(p.engine.tenantOptions.menuItems, item.BindMenuItem())
	}

	return p
}

// WithoutTenantSwitcher leaves the user's other tenants out of the tenant
// menu, which keeps its items, as Filament's tenantSwitcher(false).
func (p *Panel[U]) WithoutTenantSwitcher() *Panel[U] {
	p.engine.tenantOptions.withoutSwitcher = true

	return p
}

// WithoutTenantMenu leaves out the tenant menu, its switcher and its items
// with it, as Filament's tenantMenu(false).
func (p *Panel[U]) WithoutTenantMenu() *Panel[U] {
	p.engine.tenantOptions.withoutMenu = true

	return p
}

// One endpoint takes the runs, so no two actions may share a name.
func (p *panel) bindTenantMenu() []error {
	var problems []error
	p.tenantOptions.menuActions = map[*bind.MenuItem]*bind.Action{}
	names := map[string]bool{}
	for _, item := range p.tenantOptions.menuItems {
		if err := item.Problem(); err != nil {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's tenant menu: %w", p.id, err))
			continue
		}
		if item.Action == nil {
			continue
		}
		action, err := item.Action.BindMenuAction(bind.ActionTarget{User: p.users.Type()})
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

// Inertia shares the props before the tenant's route identifies the tenant, so each reads it when the page renders.
func (p *panel) shareTenant(r *web.Request, panel, props inertia.Props, member auth.Authenticatable) {
	if p.tenancy == nil {
		return
	}
	panel["tenant"] = inertia.Lazy(func(ctx context.Context) (*schema.PanelTenant, error) {
		if member == nil {
			return nil, nil
		}
		ctx, _, err := p.openPage(ctx, r, member)
		if err != nil {
			return nil, err
		}
		current, ok := tenantOf(ctx)
		if !ok {
			return nil, nil
		}
		return p.panelTenant(ctx, current)
	})
	if member == nil || r.PathValue("tenant") == "" || p.tenantOptions.withoutMenu || p.tenantOptions.withoutSwitcher {
		return
	}
	switchPath := tenant.SwitchPath(r.Route().URI, r.URL.Path, p.path, p.tenantOptions.domain != "")
	props["tenants"] = inertia.Optional(func(ctx context.Context) ([]schema.TenantItem, error) {
		ctx, _, err := p.openPage(ctx, r, member)
		if err != nil {
			return nil, err
		}
		return p.otherTenants(ctx, member, switchPath)
	})
}

func (p *panel) panelTenant(ctx context.Context, current tenant.Current) (*schema.PanelTenant, error) {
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

func (p *panel) tenantMenu(ctx context.Context, current tenant.Current) (schema.TenantMenu, error) {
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
	link := func(page *schemaPage, url func() (string, error)) (*schema.MenuItem, error) {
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
		return &schema.MenuItem{Label: page.pageTitle(ctx), URL: &to, Icon: page.navigation.icon}, nil
	}
	var err error
	if menu.Profile, err = link(p.tenantOptions.profile, func() (string, error) {
		return p.tenantURL(ctx, current.Segment, "/"+p.tenantOptions.profile.path())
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
		return p.ownURL(ctx, p.path+"/"+p.tenantOptions.registration.path()), nil
	}); err != nil {
		return schema.TenantMenu{}, err
	}
	menu.IconNodes = icons.Of(menu)

	return menu, nil
}

// A segment that isn't one label of a host has no URL with a tenant domain.
func (p *panel) tenantURL(ctx context.Context, segment, path string) (string, error) {
	home, err := urls.Route(ctx, "halogen."+p.id+".dashboard", "tenant", segment)
	if err != nil {
		return "", err
	}

	return home + path, nil
}

// The switch keeps the page that the user is on, without its record.
func (p *panel) otherTenants(ctx context.Context, user auth.Authenticatable, switchPath string) ([]schema.TenantItem, error) {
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

func (p *panel) tenantMenuRoute(route *routing.Router) {
	precognitive(route).Post("/tenant-menu/actions/{action}", p.runTenantMenuAction).Name("tenant-menu.actions")
}

func (p *panel) runTenantMenuAction(r *web.Request) *web.Response {
	name := r.PathValue("action")
	for _, action := range p.tenantOptions.menuActions {
		if action.Schema.Name == name && !p.tenantOptions.withoutMenu {
			return p.runMenuAction(r, action, "tenant-menu|"+name)
		}
	}

	return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
}

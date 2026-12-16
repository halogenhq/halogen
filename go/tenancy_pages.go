package halogen

import (
	"context"
	"fmt"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/routing"

	"halogenhq.dev/halogen/internal/rows"
)

// TenantRegistration adds page, a schema page, as the page that registers a
// new tenant, at its slug under the panel's own path, such as {panel}/new,
// outside any tenant, as Filament's tenantRegistration: its submit creates
// the tenant with the user as its first member, and its RedirectFunc leads
// to tenancy.URL. The tenant menu links to it for the users whom its
// ability allows, and a user who belongs to no tenant lands there. It has no
// item in the sidebar, which belongs to a tenant.
//
// The panel fails to boot as with Pages, and without Tenant.
func (p *Panel[U]) TenantRegistration(page PanelPage[U]) *Panel[U] {
	p.engine.checks.sets("TenantRegistration")
	p.engine.tenantOptions.registration = page.panelPage(p)

	return p.Pages(page)
}

// TenantProfile adds page, a schema page, as the page that edits the
// current tenant, at its slug under the tenant, such as
// {panel}/{tenant}/publication, as Filament's tenantProfile: its MountFunc
// reads the tenant with tenancy.Key and its SubmitFunc updates it. The
// tenant menu links to it for the users whom its ability allows, in place
// of an item in the sidebar, and it stays open to a tenant that isn't
// subscribed.
//
// The panel fails to boot as with Pages, and without Tenant.
func (p *Panel[U]) TenantProfile(page PanelPage[U]) *Panel[U] {
	p.engine.checks.sets("TenantProfile")
	p.engine.tenantOptions.profile = page.panelPage(p)

	return p.Pages(page)
}

func (p *panel) isTenantPage(page *schemaPage) bool {
	return page != nil && (page == p.tenantOptions.registration || page == p.tenantOptions.profile)
}

func (p *panel) tenantPageRoutes(route *routing.Router) {
	for _, page := range p.pages {
		if page != p.tenantOptions.registration {
			page.routes(p, route.Middleware(p.pageGate(page)))
		}
	}
	for _, page := range p.customPages {
		page.routes(p, route.Middleware(p.pageGate(page)))
	}
}

// RequiresTenantSubscription requires the tenant's subscription before the
// page, in a panel with a billing provider, whatever the panel's
// RequiresTenantSubscription.
func (pg *Page[D, U]) RequiresTenantSubscription() *Page[D, U] {
	pg.engine.subscription = new(true)

	return pg
}

// WithoutTenantSubscription keeps the page open to a tenant that isn't
// subscribed, in a panel that RequiresTenantSubscription.
func (pg *Page[D, U]) WithoutTenantSubscription() *Page[D, U] {
	pg.engine.subscription = new(false)

	return pg
}

func (pg *schemaPage) tenantSubscription() *bool { return pg.subscription }

// RedirectFunc leads the page, once its submit succeeded, to the URL that
// redirect returns for the user and the data that they submitted, in place
// of the page itself, such as the home of the tenant that a registration
// page created:
//
//	page.RedirectFunc(func(ctx context.Context, _ *models.User, data NewPublication) (string, error) {
//		return tenancy.URL(ctx, &models.Publication{Slug: data.Slug})
//	})
func (pg *Page[D, U]) RedirectFunc(redirect func(ctx context.Context, user *U, data D) (string, error)) *Page[D, U] {
	pg.engine.redirect = func(ctx context.Context, data any) (string, error) {
		return redirect(ctx, auth.User[U](ctx), *rows.As[D](data))
	}

	return pg
}

// RequiresTenantSubscription requires the tenant's subscription before the
// page, in a panel with a billing provider, whatever the panel's
// RequiresTenantSubscription.
func (c *CustomPage[U]) RequiresTenantSubscription() *CustomPage[U] {
	c.engine.subscription = new(true)

	return c
}

// WithoutTenantSubscription keeps the page open to a tenant that isn't
// subscribed, in a panel that RequiresTenantSubscription.
func (c *CustomPage[U]) WithoutTenantSubscription() *CustomPage[U] {
	c.engine.subscription = new(false)

	return c
}

func (c *customPage) tenantSubscription() *bool { return c.subscription }

func (p *panel) tenancyProblems() []error {
	options := &p.tenantOptions
	setters := []struct {
		name  string
		isSet bool
	}{
		{"TenantSlugAttribute", options.attribute != nil},
		{"TenantRoutePrefix", options.prefix != ""},
		{"TenantDomain", options.domain != ""},
		{"TenantMiddleware", len(options.middleware) > 0},
		{"TenantMenuItems", len(options.menuItems) > 0},
		{"TenantRegistration", options.registration != nil},
		{"TenantProfile", options.profile != nil},
		{"TenantBillingProvider", options.billing != nil},
		{"TenantBillingRouteSlug", options.billingSlug != ""},
		{"RequiresTenantSubscription", options.requires},
	}
	var problems []error
	fail := func(format string, args ...any) {
		problems = append(problems, fmt.Errorf("halogen: the %s panel: "+format, append([]any{p.id}, args...)...))
	}
	if p.tenancy == nil {
		for _, setter := range setters {
			if setter.isSet {
				fail("it sets %s without tenants: name them with Tenant", setter.name)
			}
		}
		return problems
	}
	options.column = ""
	if options.attribute != nil {
		model, column, err := options.attribute()
		switch {
		case err != nil:
			fail("its tenant slug attribute: %w", err)
		case model != p.tenancy.model():
			fail("its tenant slug attribute is a column of %s, and its tenants are %s", model.Name(), p.tenancy.model().Name())
		default:
			options.column = column
		}
	}
	if err := p.tenancy.boot(p.users.New(), options.column); err != nil {
		fail("%w", err)
	}
	if options.domain != "" {
		for _, setter := range setters[:2] {
			if setter.isSet {
				fail("it answers its tenants on their own hosts with TenantDomain, where %s has no path to shape: remove it", setter.name)
			}
		}
	}
	if options.billing != nil && options.billing.model() != p.tenancy.model() {
		fail("its billing provider bills %s, and its tenants are %s", options.billing.model().Name(), p.tenancy.model().Name())
	}
	if options.billing == nil {
		if requiring := p.subscriptionOverrides(); len(requiring) > 0 {
			verb := "says"
			if len(requiring) > 1 {
				verb = "say"
			}
			fail("%s %s whether a tenant's subscription is required, which no billing provider confirms: add one with TenantBillingProvider", andList(requiring), verb)
		}
	}
	if options.billing != nil {
		slug := p.billingSlug()
		taken := slices.ContainsFunc(p.resources, func(resource *resource) bool { return resource.Labels().Slug == slug }) ||
			slices.ContainsFunc(p.pages, func(page *schemaPage) bool { return page.path() == slug }) ||
			slices.ContainsFunc(p.customPages, func(page *customPage) bool { return page.slug == slug })
		if taken {
			fail("its tenants' billing route slug %s is a resource's or a page's: give it another with TenantBillingRouteSlug", slug)
		}
	}

	actions, unbound := bindMenuItems("the "+p.id+" panel's tenant menu", p.users.Type(), p.tenantOptions.menuItems)
	p.tenantOptions.menuActions = actions

	return append(problems, unbound...)
}

func (p *panel) subscriptionOverrides() []string {
	var named []string
	if p.tenantOptions.requires {
		named = append(named, "the panel")
	}
	for _, resource := range p.resources {
		if subscriptionOf(resource) != nil {
			named = append(named, "the "+resource.Labels().Slug+" resource")
		}
	}
	for _, page := range p.pages {
		if subscriptionOf(page) != nil {
			named = append(named, "the "+page.path()+" page")
		}
	}
	for _, page := range p.customPages {
		if subscriptionOf(page) != nil {
			named = append(named, "the "+page.slug+" page")
		}
	}

	return named
}

func andList(items []string) string {
	if len(items) < 2 {
		return strings.Join(items, "")
	}

	return strings.Join(items[:len(items)-1], ", ") + " and " + items[len(items)-1]
}

package halogen

import (
	"context"
	"fmt"
	"net/http"
	"net/url"
	"reflect"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/tenant"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/tenancy"
)

// A job reads the tenant of the request that dispatched it.
func tenantOf(ctx context.Context) (tenant.Current, bool) {
	return tenant.Of(ctx)
}

type members[U any] interface {
	model() reflect.Type
	keyType() reflect.Type
	// attribute is the slug attribute's column, or "" for the route key.
	boot(attribute string) error
	identify(r *web.Request, user *U) (tenant.Current, error)
	defaultTenant(ctx context.Context, user *U) (tenant.Current, bool, error)
	memberships(ctx context.Context, user *U) ([]tenant.Current, error)
	// A delivery under the tenant asks it again before it reaches the user.
	membership(ctx context.Context, user *U, key string) (tenant.Current, bool, error)
	// record is a pointer to a tenant, and one of another model gives false.
	currentOf(record any) (tenant.Current, bool, error)
}

// Tenant gives the panel tenants of the model T, such as publications, as
// Filament's tenant: its pages move under {path}/{tenant}, where {tenant}
// is the tenant's route key, or its TenantSlugAttribute, after the
// TenantRoutePrefix, or onto the tenant's host with a TenantDomain. A user
// opens only the tenants that their tenancy.HasTenants[T] gives access to,
// a 404 otherwise, and each resource keeps to the records that the URL's
// tenant owns, which it declares with TenantOwnershipRelationship, or else
// to none with WithoutTenantScope. T implements tenancy.Tenant, which names
// it in the tenant menu. The panel's own path and the login lead to the
// user's default tenant; a user of none goes to the TenantRegistration
// page, or gets a 403 when the panel has none.
func (p *Panel[U]) Tenant[T any]() *Panel[U] {
	p.checks.sets("Tenant")
	p.tenancy = &tenants[U, T]{}

	return p
}

// TenantSlugAttribute finds the panel's tenants by field's column, such as
// func(p *models.Publication) *string { return &p.Slug }, in their URLs
// rather than by their route key, as Filament's slugAttribute:
// {panel}/{tenant:slug}. The panel fails to boot when T isn't its tenants'
// model or the field isn't a column of it, and with a TenantDomain, whose
// host label is the route key.
func (p *Panel[U]) TenantSlugAttribute[T, V any](field func(t *T) *V) *Panel[U] {
	p.checks.sets("TenantSlugAttribute")
	p.tenantOptions.attribute = func() (reflect.Type, string, error) {
		probe, t := bind.NewProbe[T]()
		resolved, err := probe.Resolve(field(t))

		return reflect.TypeFor[T](), resolved.Column, err
	}

	return p
}

// TenantRoutePrefix puts the tenants' URLs under prefix, as
// TenantRoutePrefix("publication") does for {panel}/publication/{tenant},
// so that a tenant's slug never meets a path of the panel's own. The panel
// fails to boot when prefix isn't one path segment of letters, digits, -
// and _.
func (p *Panel[U]) TenantRoutePrefix(prefix string) *Panel[U] {
	p.checks.sets("TenantRoutePrefix")
	if !isSegment(prefix) {
		p.checks.problem(fmt.Errorf("the tenants' route prefix %q isn't one path segment of letters, digits, - and _", prefix))
	}
	p.tenantOptions.prefix = prefix

	return p
}

// TenantMiddleware adds middleware to the routes under a tenant, which runs
// once the panel found the tenant and checked that the user belongs to it,
// as Filament's tenantMiddleware: it may read the tenant with tenancy.Key.
func (p *Panel[U]) TenantMiddleware(middleware ...web.Middleware) *Panel[U] {
	p.tenantOptions.middleware = append(p.tenantOptions.middleware, middleware...)

	return p
}

// TenantDomain answers each tenant on a host of its own, as Filament's
// tenantDomain: with TenantDomain("{tenant}.example.com"), The Forge's
// posts are at forge.example.com{panel}/posts rather than
// {panel}/forge/posts, through Laravel for Go's domain routes. The host's
// {tenant} label is the tenant's route key, which the model's RouteKeyName
// sets.
//
// The tenant's pages answer on its host alone, and a host whose tenant
// doesn't exist or that the user doesn't belong to is a 404. The panel's
// own pages, the login, the registration of a tenant and the user's
// password, answer on APP_URL's host, where the panel's own links lead. The
// session reaches every tenant's host when SESSION_DOMAIN is the parent
// domain, such as .example.com, and in production every host is one that
// the application's TrustHosts answers.
//
// The panel fails to boot when domain isn't a host with one {tenant} label,
// and with a TenantSlugAttribute or a TenantRoutePrefix, which shape the
// tenant's path.
func (p *Panel[U]) TenantDomain(domain string) *Panel[U] {
	p.checks.sets("TenantDomain")
	if problem := tenant.DomainProblem(domain); problem != "" {
		p.checks.problem(fmt.Errorf("%s", problem))
	}
	p.tenantOptions.domain = domain

	return p
}

type tenantOptions[U auth.Authenticatable] struct {
	attribute       func() (reflect.Type, string, error)
	column          string
	prefix          string
	domain          string
	middleware      []web.Middleware
	menuItems       []*navigation.MenuItem[U]
	menuActions     map[*navigation.MenuItem[U]]*bind.Action
	withoutSwitcher bool
	withoutMenu     bool
	registration    PanelPage[U]
	profile         PanelPage[U]
	billing         tenantBilling
	billingSlug     string
	requires        bool
}

func isSegment(segment string) bool {
	return segment != "" && !strings.ContainsFunc(segment, func(c rune) bool {
		return (c < 'a' || c > 'z') && (c < 'A' || c > 'Z') && (c < '0' || c > '9') && c != '-' && c != '_'
	})
}

type tenants[U, T any] struct {
	keyColumn string
	// The slug attribute's column, or else the model's route key.
	segmentColumn string
}

func (t *tenants[U, T]) model() reflect.Type {
	return reflect.TypeFor[T]()
}

func (t *tenants[U, T]) keyType() reflect.Type {
	key, err := model.KeyField(t.model())
	if err != nil {
		return nil
	}

	return key.Type
}

func (t *tenants[U, T]) boot(attribute string) error {
	tenants := t.model()
	if _, ok := any((*U)(nil)).(tenancy.HasTenants[T]); !ok {
		user := reflect.TypeFor[U]().Name()
		return fmt.Errorf("its users belong to no tenants: implement tenancy.HasTenants[%s] on %s, with Tenants and CanAccessTenant", tenants.Name(), user)
	}
	if _, ok := any((*T)(nil)).(tenancy.Tenant); !ok {
		return fmt.Errorf("its tenants, %s, have no name for the tenant menu: implement tenancy.Tenant on %s, with TenantName", tenants.Name(), tenants.Name())
	}
	key, err := bind.KeyColumn(tenants)
	if err != nil {
		return fmt.Errorf("its tenants, %s: %w", tenants.Name(), err)
	}
	t.keyColumn, t.segmentColumn = key, key
	if named, ok := any(new(T)).(routeKeyNamer); ok {
		t.segmentColumn = named.RouteKeyName()
	}
	if attribute != "" {
		t.segmentColumn = attribute
	}

	return nil
}

func (t *tenants[U, T]) identify(r *web.Request, user *U) (tenant.Current, error) {
	record, err := model.Query[T]().FromRouteBy(r, "tenant", t.segmentColumn)
	if err != nil {
		return tenant.Current{}, err
	}
	allowed, err := any(user).(tenancy.HasTenants[T]).CanAccessTenant(r, &record)
	if err != nil {
		return tenant.Current{}, err
	}
	if !allowed {
		return tenant.Current{}, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return t.current(&record)
}

func (t *tenants[U, T]) defaultTenant(ctx context.Context, user *U) (tenant.Current, bool, error) {
	member := any(user).(tenancy.HasTenants[T])
	var record *T
	if chooser, ok := any(user).(tenancy.HasDefaultTenant[T]); ok {
		chosen, err := chooser.DefaultTenant(ctx)
		if err != nil {
			return tenant.Current{}, false, err
		}
		record = chosen
	}
	if record == nil {
		all, err := member.Tenants(ctx)
		if err != nil || len(all) == 0 {
			return tenant.Current{}, false, err
		}
		record = &all[0]
	}
	allowed, err := member.CanAccessTenant(ctx, record)
	if err != nil || !allowed {
		return tenant.Current{}, false, err
	}
	current, err := t.current(record)

	return current, err == nil, err
}

func (t *tenants[U, T]) memberships(ctx context.Context, user *U) ([]tenant.Current, error) {
	all, err := any(user).(tenancy.HasTenants[T]).Tenants(ctx)
	if err != nil {
		return nil, err
	}
	memberships := make([]tenant.Current, 0, len(all))
	for i := range all {
		current, err := t.current(&all[i])
		if err != nil {
			return nil, err
		}
		memberships = append(memberships, current)
	}

	return memberships, nil
}

func (t *tenants[U, T]) membership(ctx context.Context, user *U, key string) (tenant.Current, bool, error) {
	member := any(user).(tenancy.HasTenants[T])
	all, err := member.Tenants(ctx)
	if err != nil {
		return tenant.Current{}, false, err
	}
	for i := range all {
		current, err := t.current(&all[i])
		if err != nil {
			return tenant.Current{}, false, err
		}
		if plainKey(current.Key) != key {
			continue
		}
		allowed, err := member.CanAccessTenant(ctx, &all[i])

		return current, allowed && err == nil, err
	}

	return tenant.Current{}, false, nil
}

func (t *tenants[U, T]) currentOf(record any) (tenant.Current, bool, error) {
	typed, ok := record.(*T)
	if !ok {
		return tenant.Current{}, false, nil
	}
	current, err := t.current(typed)

	return current, true, err
}

func (t *tenants[U, T]) current(record *T) (tenant.Current, error) {
	key, err := model.RouteKey(record, t.keyColumn)
	if err != nil {
		return tenant.Current{}, err
	}
	segment, err := model.RouteKey(record, t.segmentColumn)
	if err != nil {
		return tenant.Current{}, err
	}
	current := tenant.Current{Key: key, Segment: fmt.Sprint(segment), Model: t.model().String(), Record: record}
	if named, ok := any(record).(tenancy.Tenant); ok {
		current.Name = named.TenantName()
	}
	if avatar, ok := any(record).(tenancy.HasTenantAvatar); ok {
		current.AvatarURL = avatar.TenantAvatarURL()
	}
	if labeled, ok := any(record).(tenancy.HasCurrentTenantLabel); ok {
		current.Label = new(labeled.CurrentTenantLabel())
	}

	return current, nil
}

// The jobs that a request dispatches carry it too.
func (p *Panel[U]) tenantRouting() tenant.Routing {
	return tenant.Routing{
		Panel:     p.id,
		Path:      p.path,
		Prefix:    p.tenantOptions.prefix,
		Attribute: p.tenantOptions.column,
		Domain:    p.tenantOptions.domain,
	}
}

func (p *Panel[U]) withTenant(ctx context.Context, current tenant.Current) context.Context {
	return tenant.With(ctx, current, p.tenantRouting())
}

func (p *Panel[U]) tenantRoutePath() string {
	parameter := "{tenant}"
	if p.tenantOptions.column != "" {
		parameter = "{tenant:" + p.tenantOptions.column + "}"
	}
	if p.tenantOptions.prefix != "" {
		return "/" + p.tenantOptions.prefix + "/" + parameter
	}

	return "/" + parameter
}

func (p *Panel[U]) tenantPath(r *web.Request) string {
	segment := r.PathValue("tenant")
	if p.tenancy == nil || segment == "" || p.tenantOptions.domain != "" {
		return ""
	}
	if p.tenantOptions.prefix != "" {
		return "/" + p.tenantOptions.prefix + "/" + url.PathEscape(segment)
	}

	return "/" + url.PathEscape(segment)
}

func (p *Panel[U]) isOutsideTenant(r *web.Request) bool {
	return p.tenancy != nil && r.PathValue("tenant") == ""
}

func (p *Panel[U]) tenantGroup(member *routing.Router, register func(route *routing.Router)) {
	group := member.Prefix(p.tenantRoutePath())
	if p.tenantOptions.domain != "" {
		group = member.Domain(p.tenantOptions.domain)
	}
	group.Middleware(append([]web.Middleware{web.MiddlewareFunc(p.identifyTenant)}, p.tenantOptions.middleware...)...).Group(register)
}

// A tenant's host may differ from the page's, which only a full page load reaches.
func (p *Panel[U]) redirectAcross(url string) *web.Response {
	if p.tenancy != nil && p.tenantOptions.domain != "" {
		return inertia.Location(url)
	}

	return web.Redirect(url)
}

// A tenant that the user may not access is a 404, like one that doesn't exist.
func (p *Panel[U]) identifyTenant(r *web.Request, next web.Next) *web.Response {
	user := auth.User[U](r)
	if user == nil {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	current, err := p.tenancy.identify(r, user)
	if err != nil {
		return web.Fail(err)
	}

	return next(r.WithContext(p.withTenant(r.Context(), current)))
}

func (p *Panel[U]) defaultTenant(r *web.Request) *web.Response {
	current, ok, err := p.tenancy.defaultTenant(r, auth.User[U](r))
	if err != nil {
		return web.Fail(err)
	}
	// A tenant whose segment can't be a label of its host has no home on a
	// tenant domain.
	if ok && (p.tenantOptions.domain == "" || tenant.IsHostLabel(current.Segment)) {
		home, err := urls.Route(r, "halogen."+p.id+".dashboard", "tenant", current.Segment)
		if err != nil {
			return web.Fail(err)
		}
		return p.redirectAcross(home)
	}
	if registration := p.tenantOptions.registration; registration != nil {
		allowed, err := isAllowed(registration.allows(r))
		if err != nil {
			return web.Fail(err)
		}
		if allowed {
			return web.Redirect(p.ownURL(r, p.path+"/"+registration.pageSlug()))
		}
	}

	return web.Fail(web.Errorf(http.StatusForbidden, "%s", p.trans(r, "tenancy.waiting", nil)))
}

package halogen

import (
	"context"
	"fmt"
	"net/http"
	"net/url"
	"reflect"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/config"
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

// ResourceTenancy is how a resource's records belong to the tenants of a
// panel with tenants, which every resource of such a panel declares.
type ResourceTenancy interface {
	// HasTenantOwnership reports whether the resource declares what holds
	// its records' tenant, or that its records belong to none.
	HasTenantOwnership() bool
}

// tenantOf returns the tenant of ctx's request, once the panel identified
// it, or of the request that dispatched ctx's job.
func tenantOf(ctx context.Context) (tenant.Current, bool) {
	return tenant.Of(ctx)
}

// members is a panel's tenants and their members, of the model that
// Panel.Tenant names, whatever its type.
type members[U any] interface {
	// model returns the tenants' model.
	model() reflect.Type
	// keyType returns the type of the tenants' key, which an owned
	// record's column holds.
	keyType() reflect.Type
	// boot returns what keeps the tenancy from working, such as a user type
	// that doesn't implement tenancy.HasTenants, with attribute, the slug
	// attribute's column, or "" for the route key.
	boot(attribute string) error
	// identify returns the tenant that r's route names when user may
	// access it, or an error that answers 404.
	identify(r *web.Request, user *U) (tenant.Current, error)
	// defaultTenant returns user's default tenant, when they have one that
	// they may access.
	defaultTenant(ctx context.Context, user *U) (tenant.Current, bool, error)
	// memberships returns the tenants that user belongs to, in order.
	memberships(ctx context.Context, user *U) ([]tenant.Current, error)
	// membership returns the tenant whose key, as text, is key, when user
	// belongs to it and may access it now: what a delivery under that
	// tenant checks again before it reaches them.
	membership(ctx context.Context, user *U, key string) (tenant.Current, bool, error)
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

// tenantOptions is how a panel's tenants answer and what their menu holds,
// which the panel's Tenant setters set in any order.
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

// isSegment reports whether segment is one path segment of letters,
// digits, - and _.
func isSegment(segment string) bool {
	return segment != "" && !strings.ContainsFunc(segment, func(c rune) bool {
		return (c < 'a' || c > 'z') && (c < 'A' || c > 'Z') && (c < '0' || c > '9') && c != '-' && c != '_'
	})
}

// tenants is the tenancy of a panel whose users of type U belong to tenants
// of the model T.
type tenants[U, T any] struct {
	keyColumn string
	// segmentColumn is the column of a tenant's segment: the slug
	// attribute's, or else the model's route key.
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
	if named, ok := any(new(T)).(interface{ RouteKeyName() string }); ok {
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

// current returns record as a request under it keeps it.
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
		label := labeled.CurrentTenantLabel()
		current.Label = &label
	}

	return current, nil
}

// tenantRouting returns how the panel routes its tenants, which a request
// under a tenant and the jobs that it dispatches carry.
func (p *Panel[U]) tenantRouting() tenant.Routing {
	return tenant.Routing{
		Panel:     p.id,
		Path:      p.path,
		Prefix:    p.tenantOptions.prefix,
		Attribute: p.tenantOptions.column,
		Domain:    p.tenantOptions.domain,
	}
}

// withTenant returns ctx under current, a tenant of the panel.
func (p *Panel[U]) withTenant(ctx context.Context, current tenant.Current) context.Context {
	return tenant.With(ctx, current, p.tenantRouting())
}

// tenantRoutePath returns the path of the tenant's segment under the panel's:
// {tenant}, or {tenant:column} with a slug attribute, after the route prefix.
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

// tenantPath returns the path of r's tenant under the panel's, as
// /forge or /publication/forge, or "" outside a tenant and on a tenant's
// host, which holds the tenant in place of the path.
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

// isOutsideTenant reports whether r is a page of a panel with tenants that
// no tenant is under, such as the registration of one.
func (p *Panel[U]) isOutsideTenant(r *web.Request) bool {
	return p.tenancy != nil && r.PathValue("tenant") == ""
}

// tenantGroup registers, through register, the routes of the panel's
// tenant under member: on the tenant's host with a tenant domain, else
// under its path, with the tenant identified and the panel's tenant
// middleware after it.
func (p *Panel[U]) tenantGroup(member *routing.Router, register func(route *routing.Router)) {
	group := member.Prefix(p.tenantRoutePath())
	if p.tenantOptions.domain != "" {
		group = member.Domain(p.tenantOptions.domain)
	}
	group.Middleware(append([]web.Middleware{web.MiddlewareFunc(p.identifyTenant)}, p.tenantOptions.middleware...)...).Group(register)
}

// ownURL returns the URL of path, a path of the panel's own, such as its
// login page's: on APP_URL's host with a tenant domain, since the request
// may be on a tenant's, and else on the request's.
func (p *Panel[U]) ownURL(ctx context.Context, path string) string {
	if p.tenancy != nil && p.tenantOptions.domain != "" {
		return config.From(ctx).App.URL + path
	}

	return urls.To(ctx, path)
}

// redirectAcross answers with a redirect to url, which an Inertia visit
// follows with a full page load when the panel's tenants answer on hosts of
// their own, as url may be on another host than the page's.
func (p *Panel[U]) redirectAcross(url string) *web.Response {
	if p.tenancy != nil && p.tenantOptions.domain != "" {
		return inertia.Location(url)
	}

	return web.Redirect(url)
}

// identifyTenant finds the tenant that the request's URL or host names, and
// lets the request through under it when the user may access it: any other
// tenant, or one that doesn't exist, is a 404.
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

// defaultTenant sends the user from the panel's own path to their default
// tenant's home, on its host with a tenant domain, which an Inertia visit
// reaches through a full page load. A user who belongs to no tenant goes to
// the page that registers one when the panel has it and they may open it,
// and otherwise learns that they wait for one, a 403.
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

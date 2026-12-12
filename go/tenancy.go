package halogen

import (
	"context"
	"fmt"
	"net/http"
	"reflect"

	"go.laravel.com/auth"
	"go.laravel.com/model"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
)

// HasTenants is a user who belongs to tenants of the model T, such as the
// publications a writer works for, which a panel with Tenant[T] requires of
// its users, as Filament's HasTenants:
//
//	func (u User) Tenants(ctx context.Context) ([]Publication, error) {
//		return model.Related[Publication](&u, "publications").Get(ctx)
//	}
//
//	func (u User) CanAccessTenant(ctx context.Context, publication *Publication) (bool, error) {
//		return model.Related[Publication](&u, "publications").Where("id", "=", publication.ID).Exists(ctx)
//	}
type HasTenants[T any] interface {
	// Tenants returns the tenants that the user belongs to, in order.
	Tenants(ctx context.Context) ([]T, error)
	// CanAccessTenant reports whether the user may open the panel under
	// tenant: a request under another tenant is a 404, as if the tenant
	// didn't exist.
	CanAccessTenant(ctx context.Context, tenant *T) (bool, error)
}

// HasDefaultTenant is a user who chooses the tenant that the panel's own
// path and the login lead to, which is otherwise the first of their
// tenants, as Filament's HasDefaultTenant.
type HasDefaultTenant[T any] interface {
	// DefaultTenant returns the user's default tenant, or nil for none.
	DefaultTenant(ctx context.Context) (*T, error)
}

// ResourceTenancy is how a resource's records belong to the tenants of a
// panel with tenants, which every resource of such a panel declares.
type ResourceTenancy interface {
	// HasTenantOwnership reports whether the resource declares the column
	// that holds its records' tenant, or that its records belong to none.
	HasTenantOwnership() bool
}

// currentTenant is the tenant that a request's URL names, once the panel
// found it and the user may access it.
type currentTenant struct {
	// key is the tenant's ID, which the records it owns hold.
	key any
	// segment is the tenant's route key, its segment of the panel's URLs.
	segment string
}

// tenantKey is the context key of the request's tenant.
type tenantKey struct{}

// tenantOf returns the tenant that ctx's request is under, if any.
func tenantOf(ctx context.Context) (currentTenant, bool) {
	tenant, ok := ctx.Value(tenantKey{}).(currentTenant)

	return tenant, ok
}

// TenantKey returns the key of the tenant that ctx's request is under, such
// as a publication's ID for a query of the host's own beside the panel's,
// and false outside a request under a tenant or for a tenant whose key isn't
// a K.
func TenantKey[K any](ctx context.Context) (K, bool) {
	tenant, ok := tenantOf(ctx)
	key, isK := tenant.key.(K)

	return key, ok && isK
}

// tenancy is a panel's tenants, of a model that the panel's setter names.
type tenancy[U any] interface {
	// boot returns what keeps the tenancy from working, such as a user type
	// that doesn't implement HasTenants.
	boot() error
	// identify returns the tenant that r's route names when user may access
	// it, or an error that answers 404.
	identify(r *web.Request, user *U) (currentTenant, error)
	// defaultSegment returns the segment of user's default tenant, or false
	// when they belong to none.
	defaultSegment(ctx context.Context, user *U) (string, bool, error)
}

// Tenant gives the panel tenants of the model T, such as publications: its
// pages move under {path}/{tenant}, where {tenant} is the tenant's route
// key, a user opens only the tenants that their HasTenants[T] gives access
// to, and each resource keeps to the records that the URL's tenant owns,
// which it declares with TenantOwnershipRelationship, or else to none with
// WithoutTenantScope.
func (p *Panel[U]) Tenant[T any]() *Panel[U] {
	p.tenancy = &tenants[U, T]{}

	return p
}

// tenants is the tenancy of a panel whose users of type U belong to tenants
// of the model T.
type tenants[U, T any] struct {
	keyColumn string
	routeKey  string
}

func (t *tenants[U, T]) boot() error {
	model := reflect.TypeFor[T]()
	if _, ok := any((*U)(nil)).(HasTenants[T]); !ok {
		user := reflect.TypeFor[U]().Name()
		return fmt.Errorf("its users belong to no tenants: implement halogen.HasTenants[%s] on %s, with Tenants and CanAccessTenant", model.Name(), user)
	}
	key, err := bind.KeyColumn(model)
	if err != nil {
		return fmt.Errorf("its tenants, %s: %w", model.Name(), err)
	}
	t.keyColumn, t.routeKey = key, key
	if named, ok := any(new(T)).(interface{ RouteKeyName() string }); ok {
		t.routeKey = named.RouteKeyName()
	}

	return nil
}

func (t *tenants[U, T]) identify(r *web.Request, user *U) (currentTenant, error) {
	tenant, err := model.Query[T]().FromRouteBy(r, "tenant", t.routeKey)
	if err != nil {
		return currentTenant{}, err
	}
	allowed, err := any(user).(HasTenants[T]).CanAccessTenant(r, &tenant)
	if err != nil {
		return currentTenant{}, err
	}
	if !allowed {
		return currentTenant{}, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return t.current(&tenant)
}

func (t *tenants[U, T]) defaultSegment(ctx context.Context, user *U) (string, bool, error) {
	var tenant *T
	if chooser, ok := any(user).(HasDefaultTenant[T]); ok {
		chosen, err := chooser.DefaultTenant(ctx)
		if err != nil {
			return "", false, err
		}
		tenant = chosen
	}
	if tenant == nil {
		all, err := any(user).(HasTenants[T]).Tenants(ctx)
		if err != nil || len(all) == 0 {
			return "", false, err
		}
		tenant = &all[0]
	}
	current, err := t.current(tenant)

	return current.segment, err == nil, err
}

// current returns tenant as a request under it keeps it.
func (t *tenants[U, T]) current(tenant *T) (currentTenant, error) {
	key, err := model.RouteKey(tenant, t.keyColumn)
	if err != nil {
		return currentTenant{}, err
	}
	segment, err := model.RouteKey(tenant, t.routeKey)
	if err != nil {
		return currentTenant{}, err
	}

	return currentTenant{key: key, segment: fmt.Sprint(segment)}, nil
}

// identifyTenant finds the tenant that the request's URL names, and lets the
// request through under it when the user may access it: any other tenant,
// or one that doesn't exist, is a 404.
func (p *Panel[U]) identifyTenant(r *web.Request, next web.Next) *web.Response {
	user := auth.User[U](r)
	if user == nil {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	tenant, err := p.tenancy.identify(r, user)
	if err != nil {
		return web.Fail(err)
	}

	return next(r.WithContext(context.WithValue(r.Context(), tenantKey{}, tenant)))
}

// defaultTenant sends the user from the panel's own path to their default
// tenant's home, or tells a user who belongs to no tenant yet that they
// wait for one.
func (p *Panel[U]) defaultTenant(r *web.Request) *web.Response {
	segment, ok, err := p.tenancy.defaultSegment(r, auth.User[U](r))
	if err != nil {
		return web.Fail(err)
	}
	if !ok {
		return web.Fail(web.Errorf(http.StatusForbidden, "%s", p.trans(r, "tenancy.waiting", nil)))
	}

	return web.Redirect(urls.To(r, p.path+"/"+segment))
}

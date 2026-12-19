// Package tenancy is what a host's code reads and implements of a panel's
// tenants, as Filament's tenancy: the users who belong to tenants, the tenant
// that the tenant menu shows, the request's tenant's key, which the jobs that
// the request dispatches carry, a tenant's URL in the panel, and the billing
// provider's hooks. A panel names its tenants with halogen.Panel.Tenant.
package tenancy

import (
	"context"
	"errors"

	"go.laravel.com/urls"

	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/tenant"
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
	// Tenants returns the tenants that the user belongs to, which the
	// tenant menu lists, in order.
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

// Tenant is a tenant model as the tenant menu shows it, by its name, as
// Filament's HasName. The method isn't Name, which a model's Name field
// would take:
//
//	func (p Publication) TenantName() string { return p.Name }
type Tenant interface {
	// TenantName returns the tenant's name, such as "The Forge".
	TenantName() string
}

// HasTenantAvatar is a tenant with an avatar, such as its logo, which the
// tenant menu shows in place of its initials, as Filament's HasAvatar.
type HasTenantAvatar interface {
	// TenantAvatarURL returns the avatar's URL, or nil for none.
	TenantAvatarURL() *string
}

// HasCurrentTenantLabel is a tenant with a line above its name in the
// tenant menu, such as "Current publication", as Filament's
// HasCurrentTenantLabel. ctx is the request's, so the line reads in its
// locale, as a catalog's message does:
//
//	func (Publication) CurrentTenantLabel(ctx context.Context) string {
//		return words.Message(ctx, "publications.current")
//	}
type HasCurrentTenantLabel interface {
	// CurrentTenantLabel returns the line above the tenant's name, or "" for
	// none.
	CurrentTenantLabel(ctx context.Context) string
}

// Key returns the key of the tenant that ctx's request is under, or of the
// request that dispatched ctx's job or workflow, such as a publication's ID
// for the host's own queries beside the panel's:
//
//	publication, ok := tenancy.Key[int64](ctx)
//
// It reports false outside a panel's request under a tenant, and for a key
// that isn't a K. A job reads the key as the JSON that its payload carries,
// so it names the type that the key decodes into, such as int64 for an ID.
func Key[K any](ctx context.Context) (K, bool) {
	return tenant.Key[K](ctx)
}

// ID returns the identity of the tenant that ctx's request is under, or of
// the request that dispatched ctx's job or workflow, whatever its model: the
// model's name and the tenant's key, as Publication:3, by which a
// credential's grant names it. A plugin that doesn't know the application's
// tenant model keeps its own rows apart by it, such as a type of tags for
// each tenant. It reports false outside a panel's request under a tenant,
// and under a tenant that the request names and hasn't found yet, as the
// shared props have it.
func ID(ctx context.Context) (string, bool) {
	current, ok := tenant.Of(ctx)
	if !ok || current.Key == nil {
		return "", false
	}

	return current.ID(), true
}

// URL returns the absolute URL of tenant's home in the panel of ctx's
// request, or of the request that dispatched ctx's job: {panel}/{tenant}
// after the panel's tenant route prefix, or on the tenant's host with a
// tenant domain, such as where a page that registers a tenant leads once it
// saved it. record is the tenant model, or a pointer to one, whose route key
// or slug attribute names it.
func URL(ctx context.Context, record any) (string, error) {
	routing, ok := tenant.RoutingOf(ctx)
	if !ok {
		return "", errors.New("halogen: tenancy.URL builds a URL in a request of a panel with tenants, or in a job that one dispatched")
	}

	return urls.Route(ctx, "halogen."+routing.Panel+".dashboard", "tenant", record)
}

// IsReservedSlug reports whether slug, in any case, is one of the paths of a
// panel with tenants, such as new, login or logout, which a page that
// registers a tenant refuses as its slug.
func IsReservedSlug(slug string) bool {
	return names.IsReservedTenantSlug(slug)
}

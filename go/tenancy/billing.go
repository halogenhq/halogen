package tenancy

import (
	"context"

	"go.laravel.com/web"
)

// BillingProvider is the billing of a panel's tenants of the model T, which
// halogen.Panel.TenantBillingProvider adds, as Filament's
// tenantBillingProvider. Halogen bundles no payment client: the provider
// answers the tenant's billing page and says whether a tenant is subscribed,
// and the panel owns the billing route, the tenant menu's item and the
// subscription that RequiresTenantSubscription asks for. A provider over
// the host's own subscriptions:
//
//	type Subscriptions struct{}
//
//	func (Subscriptions) Billing(r *web.Request, publication *models.Publication) *web.Response {
//		return web.Redirect(fmt.Sprintf("https://billing.example.com/portal/%d", publication.ID))
//	}
//
//	func (Subscriptions) IsSubscribed(ctx context.Context, publication *models.Publication) (bool, error) {
//		return model.Query[models.Subscription]().
//			Where("publication_id", "=", publication.ID).
//			Where("ends_at", ">", time.Now()).
//			Exists(ctx)
//	}
type BillingProvider[T any] interface {
	// Billing answers tenant's billing page: a redirect to the provider's
	// portal, which an Inertia visit follows with a full page load, or a
	// page of the host's.
	Billing(r *web.Request, tenant *T) *web.Response
	// IsSubscribed reports whether tenant is subscribed, which opens its
	// pages in a panel that requires it.
	IsSubscribed(ctx context.Context, tenant *T) (bool, error)
}

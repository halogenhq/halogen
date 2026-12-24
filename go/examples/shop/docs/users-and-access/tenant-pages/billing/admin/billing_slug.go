package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/docs/users-and-access/tenant-pages/billing/billing"
	"shop/models"
	"shop/policies"
)

// SubscriptionPanel serves the billing page at /shops/{store}/subscription.
func SubscriptionPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/tenant-pages/billing-slug
		Tenant[models.Store]().
		TenantBillingProvider(billing.Subscriptions{}).
		TenantBillingRouteSlug("subscription")
	//#endregion users-and-access/tenant-pages/billing-slug
}

// Package admin holds the samples for docs/users/tenant-domains-and-billing.md.
package admin

//#region users-and-access/tenant-pages/billing-2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/docs/users-and-access/tenant-pages/billing/billing"
	"shop/models"
	"shop/policies"
)

// Panel opens a store's pages once the store subscribes.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Store]().
		TenantBillingProvider(billing.Subscriptions{}).
		RequiresTenantSubscription()
}

//#endregion users-and-access/tenant-pages/billing-2

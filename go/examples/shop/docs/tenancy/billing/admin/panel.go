// Package admin holds the panel that requires a store's subscription, of the
// Go edition's page "Require a tenant subscription"
// (docs/go/tenancy/billing.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/docs/tenancy/billing/billing"
	"shop/models"
	"shop/policies"
)

//#region tenancy/billing/2

// Panel serves each store under its slug, and its pages once the store
// subscribes.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel()).
		Renderer(react.New()).
		Tenant[models.Store]().
		TenantBillingProvider(billing.Subscriptions{}).
		RequiresTenantSubscription()
}

//#endregion tenancy/billing/2

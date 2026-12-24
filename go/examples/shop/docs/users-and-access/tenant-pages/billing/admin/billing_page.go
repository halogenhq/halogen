package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/docs/users-and-access/tenant-pages/billing/billing"
	"shop/models"
	"shop/policies"
)

// BillingPanel links each store's billing from the tenant menu.
func BillingPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/tenant-pages/billing-page
		Tenant[models.Store]().
		TenantBillingProvider(billing.Subscriptions{})
	//#endregion users-and-access/tenant-pages/billing-page
}

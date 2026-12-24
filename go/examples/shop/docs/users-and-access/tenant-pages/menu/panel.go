// Package admin holds the samples for docs/users/tenant-domains-and-billing.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel links the storefront from the tenant menu.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/tenant-pages/1
		Tenant[models.Store]().
		TenantMenuItems(navigation.NewMenuItem("Storefront").
			URL("https://shop.example.com").
			OpenURLInNewTab().
			Icon(schema.IconStore))
	//#endregion users-and-access/tenant-pages/1
}

// Package admin holds the tenant menu with a link of its own, of the Go
// edition's page "Switch, register and manage tenants"
// (docs/go/tenancy/tenant-pages.md).
package admin

//#region tenancy/tenant-pages/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel links the storefront from the tenant menu.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel()).
		Renderer(react.New()).
		Tenant[models.Store]().
		TenantMenuItems(navigation.NewMenuItem[models.User]("Storefront").
			URL("https://shop.example.com").
			OpenURLInNewTab().
			Icon("store"))
}

//#endregion tenancy/tenant-pages/1

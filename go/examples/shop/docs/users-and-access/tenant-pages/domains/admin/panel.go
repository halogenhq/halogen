// Package admin holds the samples for docs/users/tenant-domains-and-billing.md.
package admin

//#region users-and-access/tenant-pages/domains-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel serves each store on a subdomain of shop.example.com.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Store]().
		TenantDomain("{tenant}.shop.example.com")
}

//#endregion users-and-access/tenant-pages/domains-1

package admin

//#region users-and-access/tenant-pages/without-tenant-menu
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// BarePanel leaves the tenant menu out.
func BarePanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Store]().
		WithoutTenantMenu()
}

//#endregion users-and-access/tenant-pages/without-tenant-menu

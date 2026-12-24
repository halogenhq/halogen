package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel opens stores and edits the current one from the tenant menu.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/tenant-pages/6
		Tenant[models.Store]().
		TenantRegistration(RegisterStorePage()).
		TenantProfile(EditStoreProfilePage())
	//#endregion users-and-access/tenant-pages/6
}

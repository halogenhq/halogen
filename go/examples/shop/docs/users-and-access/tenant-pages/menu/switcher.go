package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// SingleStorePanel keeps the menu without the other stores.
func SingleStorePanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/tenant-pages/without-tenant-switcher
		Tenant[models.Store]().
		WithoutTenantSwitcher()
	//#endregion users-and-access/tenant-pages/without-tenant-switcher
}

package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// ActionPanel runs an action from the tenant menu.
func ActionPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/tenant-pages/menu-action
		Tenant[models.Store]().
		TenantMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(RefreshStorefront{})))
	//#endregion users-and-access/tenant-pages/menu-action
}

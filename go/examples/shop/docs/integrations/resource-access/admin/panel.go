package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	orders "shop/docs/integrations/resource-access/orders/admin"
	navigation "shop/docs/panels/navigation/user-menu/admin"
	"shop/models"
	"shop/policies"
)

// CancelUnpaidOrders closes orders that have waited over a week for payment.
type CancelUnpaidOrders = navigation.CancelUnpaidOrders

//#region integrations/resource-access/panel-action

func withCancelUnpaidOrders(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.
		Actions(action.NewPanelAction(CancelUnpaidOrders{})).
		Assistant(assistant.New().Action[CancelUnpaidOrders]()).
		MCP(mcp.New().Action[CancelUnpaidOrders]()).
		API(api.New().Action[CancelUnpaidOrders]())
}

//#endregion integrations/resource-access/panel-action

//#region integrations/resource-access/open-panel

func openToAI(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.ResourcesFunc(func(_ halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
		return additions.OpenToAI()
	})
}

//#endregion integrations/resource-access/open-panel

//#region integrations/resource-access/open-plugin

func openSuppliers(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.ResourcesFunc(func(resource halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
		if resource.Labels().Slug == "suppliers" {
			return additions.OpenToAI()
		}
		return additions
	})
}

//#endregion integrations/resource-access/open-plugin

// OpenPanel opens every resource but the customers, and OpenSuppliersPanel
// none of the application's own, for the test that boots them.
func OpenPanel() *halogen.Panel[models.User] { return openToAI(resourcesPanel()) }

// OpenSuppliersPanel is OpenPanel's counterpart.
func OpenSuppliersPanel() *halogen.Panel[models.User] { return openSuppliers(resourcesPanel()) }

func resourcesPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		AccessTokens(admin.AccessTokens).
		MCP(mcp.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(orders.Orders(), customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
}

// Panel serves the page's resources, for the test that boots them.
func Panel() *halogen.Panel[models.User] {
	return withCancelUnpaidOrders(halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		AccessTokens(admin.AccessTokens).
		Conversations(admin.Conversations).
		DatabaseNotifications(admin.Notifications)).
		Resources(orders.Orders(), customers(), admin.OrderItems(), restockable(), categories(), admin.Tags())
}

// TagsPanel serves the products with their tags, for the test that boots them.
func TagsPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		AccessTokens(admin.AccessTokens).
		MCP(mcp.New()).
		DatabaseNotifications(admin.Notifications).
		Resources(orders.Orders(), admin.Customers(), admin.OrderItems(), taggable(), admin.Categories(), admin.Tags())
}

// Package admin builds the five resources of the Shop tutorial.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the team's panel at /admin.
func Panel() *halogen.Panel[models.User] {
	panel := halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		BrandName("Shop").
		BrandLogo("/logo.svg").
		DarkModeBrandLogo("/logo-dark.svg").
		BrandLogoHeight("1.75rem").
		Favicon("/favicon.svg").
		Dashboards(ShopDashboard())

	panel.NavigationGroups(navigation.NewGroup("Sales").Icon(schema.IconShoppingCart)).
		FormDefaults(halogen.NewFormDefaults().WithoutSeconds())
	//#region getting-started/tutorial/products-11
	panel.NavigationGroups(navigation.NewGroup("Catalog").Icon(schema.IconStore)).
		Resources(Products(), Categories())
	//#endregion getting-started/tutorial/products-11
	//#region getting-started/tutorial-orders/view-page-7
	panel.Resources(Orders(), Customers(), OrderItems())
	//#endregion getting-started/tutorial-orders/view-page-7

	return panel
}

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)

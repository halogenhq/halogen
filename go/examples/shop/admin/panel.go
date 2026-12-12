// Package admin is Shop's admin panel, where its team takes and ships the
// orders, looks after the customers and keeps the catalog.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the admin panel at /admin, which the whole team enters: its
// home is how the shop did over the last month, with the orders and the
// customers under Sales, the catalog's products, categories and tags under
// Catalog, the orders' lines, which the team reaches under their order, and
// the store's settings, which an admin changes. Its pickers leave out the
// seconds, since orders are placed and shipped to the minute.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		BrandName("Shop").
		Renderer(react.New()).
		NavigationGroups(
			navigation.NewGroup(sales).Icon("shopping-cart"),
			navigation.NewGroup(catalog).Icon("store"),
		).
		FormDefaults(halogen.NewFormDefaults().WithoutSeconds()).
		Dashboards(ShopDashboard()).
		Resources(Orders(), Customers(), Products(), Categories(), OrderItems(), Tags()).
		Pages(SettingsPage())
}

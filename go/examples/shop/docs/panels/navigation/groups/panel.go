// Package admin holds the panel with its sidebar's groups of the Go
// edition's page "Organize the navigation" (docs/go/panels/navigation.md).
package admin

//#region panels/navigation/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel files the orders and the customers under Sales, and the catalog
// under Catalog, which the team may fold.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		NavigationGroups(
			navigation.NewGroup(sales).Icon("shopping-cart"),
			navigation.NewGroup(catalog).Icon("store").Collapsible(),
		).
		Resources(Orders(), Customers(), Products(), Categories())
}

//#endregion panels/navigation/1

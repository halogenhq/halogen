// Package admin holds the panel with its sidebar's groups for
// docs/panels/navigation.md.
package admin

//#region panels/navigation/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel files the orders and the customers under Sales, and the catalog
// under Catalog, which the team may fold.
func Panel() *halogen.Panel[models.User] {
	products := Products()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		NavigationGroups(
			navigation.NewGroup(sales).Icon(schema.IconShoppingCart),
			navigation.NewGroup(catalog).Icon(schema.IconStore).Collapsible(),
		).
		Resources(Orders(), Customers(), products, Categories(products))
}

//#endregion panels/navigation/1

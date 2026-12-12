// Package admin holds the panel with its groups' icons and its own icons
// replaced of the Go edition's page "Icons" (docs/go/panels/icons.md).
package admin

//#region panels/icons/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel, with a cart beside Sales, a store beside
// Catalog, a chart beside its home and a search icon in its tables.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		NavigationGroups(
			navigation.NewGroup("Sales").Icon("shopping-cart"),
			navigation.NewGroup("Catalog").Icon("store"),
		).
		Icons(map[halogen.IconAlias]schema.Icon{
			halogen.IconAliasDashboardNavigationItem: "chart-no-axes-column",
			halogen.IconAliasTablesSearchField:       "text-search",
		})
}

//#endregion panels/icons/1

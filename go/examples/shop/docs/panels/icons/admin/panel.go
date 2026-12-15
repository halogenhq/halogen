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
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		NavigationGroups(
			navigation.NewGroup("Sales").Icon(schema.IconShoppingCart),
			navigation.NewGroup("Catalog").Icon(schema.IconStore),
		).
		Icons(map[schema.IconAlias]schema.Icon{
			schema.IconAliasDashboardNavigationItem: schema.IconChartNoAxesColumn,
			schema.IconAliasTablesSearchField:       schema.IconTextSearch,
		})
}

//#endregion panels/icons/1

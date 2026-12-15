// Package admin holds the categories resource under the products' item, of
// the Go edition's page "Organize the navigation"
// (docs/go/panels/navigation.md).
package admin

//#region panels/navigation/4
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// Categories shows under the products in the Catalog group, with an open
// folder while one of its pages is open.
func Categories(products *halogen.Resource[models.Product, models.User]) *halogen.Resource[models.Category, models.User] {
	return shopCategories().
		NavigationGroup(catalog).
		NavigationParentItem(products).
		NavigationIcon(schema.IconFolderTree).
		NavigationActiveIcon(schema.IconFolderOpen)
}

//#endregion panels/navigation/4

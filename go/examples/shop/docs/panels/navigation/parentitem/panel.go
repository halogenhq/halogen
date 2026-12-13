// Package admin holds the panel whose item for the categories sets its own
// parent, of the Go edition's page "Organize the navigation"
// (docs/go/panels/navigation.md).
package admin

//#region panels/navigation/5
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel shows the categories under the products.
func Panel() *halogen.Panel[models.User] {
	products, categories := Products(), Categories()

	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Resources(products, categories, Tags()).
		NavigationItems(navigation.NewResourceItem[models.User](categories).ParentItem(products))
}

//#endregion panels/navigation/5

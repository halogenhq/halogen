// Package admin holds the admin panel that links to the warehouse's, of the
// Go edition's page "Run several panels" (docs/go/panels/multiple-panels.md).
package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/docs/panels/multiple-panels/warehouse"
	"shop/models"
	"shop/policies"
)

//#region panels/multiple-panels/4

// Panel links its Sales group to the orders' list in the warehouse's panel.
func Panel() *halogen.Panel[models.User] {
	orders, packing := Orders(), warehouse.Panel()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(orders).
		NavigationItems(navigation.NewItem[models.User]("Packing table").
			URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
				return orders.IndexURLIn(ctx, packing)
			}).
			Icon(schema.IconPackage).
			Group(sales))
}

//#endregion panels/multiple-panels/4

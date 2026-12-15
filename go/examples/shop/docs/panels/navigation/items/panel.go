// Package admin holds the panel with links of its own of the Go edition's
// page "Organize the navigation" (docs/go/panels/navigation.md).
package admin

//#region panels/navigation/2
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel leads its Sales group with a link to a new order, for those who may
// take one, and links the storefront.
func Panel() *halogen.Panel[models.User] {
	orders := Orders()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Resources(orders, Customers(), Products(), Categories()).
		NavigationItems(
			navigation.NewItem[models.User]("New order").
				URLFunc(func(ctx context.Context, _ *models.User) (string, error) {
					return orders.CreateURL(ctx)
				}).
				Icon(schema.IconCirclePlus).
				Group(sales).
				Sort(0).
				VisibleFor(policies.CreateOrder),
			navigation.NewItem[models.User]("Storefront").
				URL("https://shop.example.com").
				OpenURLInNewTab().
				Icon(schema.IconExternalLink),
		)
}

//#endregion panels/navigation/2

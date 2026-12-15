// Package admin holds the panel that builds the navigation for each member,
// of the Go edition's page "Organize the navigation"
// (docs/go/panels/navigation.md).
package admin

//#region panels/navigation/6
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel groups the sidebar for the admins, and gives the staff the orders,
// the customers and the products alone.
func Panel() *halogen.Panel[models.User] {
	dashboard := ShopDashboard()
	orders, customers, products, categories := Orders(), Customers(), Products(), Categories()

	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Dashboards(dashboard).
		Resources(orders, customers, products, categories).
		NavigationFunc(func(user *models.User) *navigation.Builder[models.User] {
			builder := navigation.NewBuilder[models.User]().Items(navigation.NewPageItem[models.User](dashboard))
			switch user.Role {
			case models.RoleAdmin:
				return builder.
					Group(navigation.NewGroup(sales).Icon(schema.IconShoppingCart),
						navigation.NewResourceItem[models.User](orders),
						navigation.NewResourceItem[models.User](customers)).
					Group(navigation.NewGroup(catalog).Icon(schema.IconStore),
						navigation.NewResourceItem[models.User](products),
						navigation.NewResourceItem[models.User](categories))
			default:
				return builder.Items(
					navigation.NewResourceItem[models.User](orders),
					navigation.NewResourceItem[models.User](customers),
					navigation.NewResourceItem[models.User](products),
				)
			}
		})
}

//#endregion panels/navigation/6

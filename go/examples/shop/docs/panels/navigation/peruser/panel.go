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
		NavigationFunc(func(user *models.User) *navigation.Builder {
			builder := navigation.NewBuilder().Items(navigation.NewPageItem(dashboard))
			switch user.Role {
			case models.RoleAdmin:
				return builder.
					Group(navigation.NewGroup(sales).Icon(schema.IconShoppingCart),
						navigation.NewResourceItem(orders),
						navigation.NewResourceItem(customers)).
					Group(navigation.NewGroup(catalog).Icon(schema.IconStore),
						navigation.NewResourceItem(products),
						navigation.NewResourceItem(categories))
			default:
				return builder.Items(
					navigation.NewResourceItem(orders),
					navigation.NewResourceItem(customers),
					navigation.NewResourceItem(products),
				)
			}
		})
}

//#endregion panels/navigation/6

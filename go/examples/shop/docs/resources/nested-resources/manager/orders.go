// Package manager holds the orders whose lines show in a relation manager,
// of the Go edition's page "Nest a resource under its parent"
// (docs/go/resources/nested-resources.md).
package manager

import (
	"halogenhq.dev/halogen"

	"shop/docs/resources/nested-resources/admin"
	"shop/models"
)

// OrdersWithItems returns the orders and their lines, which each order's
// pages list under its form and its details.
func OrdersWithItems() (*halogen.Resource[models.Order, models.User], *halogen.Resource[models.OrderItem, models.User]) {
	orders, items := admin.OrdersWithItems()
	//#region resources/nested-resources/relation-manager
	orders.RelationManagers(halogen.NewResourceRelationManager(items))
	//#endregion resources/nested-resources/relation-manager

	return orders, items
}

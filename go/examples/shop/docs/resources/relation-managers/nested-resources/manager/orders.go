// Package manager holds the orders whose lines show in a relation manager, of
// the page "Nested Resources" (docs/resources/nested-resources.md).
package manager

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/docs/resources/relation-managers/nested-resources/admin"
	"shop/models"
)

// OrdersWithItems returns the orders and their lines, which each order's
// pages list under its form and its details.
func OrdersWithItems() (*halogen.Resource[models.Order, models.User], *halogen.Resource[models.OrderItem, models.User]) {
	orders, items := admin.OrdersWithItems()
	//#region resources/relation-managers/nested-resources-relation-manager
	orders.RelationManagers(halogen.NewResourceRelationManager(items))
	//#endregion resources/relation-managers/nested-resources-relation-manager

	return orders, items
}

// OrdersReadingItems lists the lines on the View page alone, with the page.
func OrdersReadingItems() (*halogen.Resource[models.Order, models.User], *halogen.Resource[models.OrderItem, models.User]) {
	orders, items := admin.OrdersWithItems()
	//#region resources/nested-resources/manager-options
	orders.RelationManagers(
		halogen.NewResourceRelationManager(items).Eager().HiddenOn(schema.OperationEdit),
	)
	//#endregion resources/nested-resources/manager-options

	return orders, items
}

package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// Orders is Shop's own orders resource, which the panel's home lists, as a
// reader's admin package holds it.
func Orders() *halogen.Resource[models.Order, models.User] {
	return shop.Orders()
}

// OrderItems is Shop's own resource of the orders' lines, which bounds the
// lines that an order's page lists.
func OrderItems() *halogen.Resource[models.OrderItem, models.User] {
	return shop.OrderItems()
}

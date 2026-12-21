package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// shopOrders is Shop's own orders resource, as a reader's admin package
// holds it.
func shopOrders() *halogen.Resource[models.Order, models.User] { return shop.Orders() }

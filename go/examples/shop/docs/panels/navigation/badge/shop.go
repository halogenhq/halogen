package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// Shop's own declarations, as a reader's admin package holds them.

func shopOrders() *halogen.Resource[models.Order, models.User] { return shop.Orders() }

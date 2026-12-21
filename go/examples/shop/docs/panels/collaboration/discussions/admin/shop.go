package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// Notifications and shopOrders are Shop's own, as a reader's admin package
// holds them.
var Notifications = shop.Notifications

func shopOrders() *halogen.Resource[models.Order, models.User] { return shop.Orders() }

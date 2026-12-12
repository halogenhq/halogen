package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// Notifications is Shop's own notifications, which the application lists
// among its packages, as a reader's admin package holds them.
var Notifications = shop.Notifications

// Products is Shop's own products resource, whose edit page a stock alert
// links, as a reader's admin package holds it.
func Products() *halogen.Resource[models.Product, models.User] {
	return shop.Products()
}

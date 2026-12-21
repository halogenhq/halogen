package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// Products is Shop's own products resource, whose edit page a stock alert
// links, as a reader's admin package holds it.
func Products() *halogen.Resource[models.Product, models.User] {
	return shop.Products()
}

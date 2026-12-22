package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// customers is Shop's own customers resource, as a reader's admin package
// holds it.
func customers() *halogen.Resource[models.Customer, models.User] {
	return shop.Customers()
}

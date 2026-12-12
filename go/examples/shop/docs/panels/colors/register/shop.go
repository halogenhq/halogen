package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// Products returns Shop's products resource, listed with FeaturedTable.
func Products() *halogen.Resource[models.Product, models.User] {
	return shop.Products().Table(FeaturedTable)
}

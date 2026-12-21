package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// shopProducts is Shop's own products resource, as a reader's admin package
// holds it.
func shopProducts() *halogen.Resource[models.Product, models.User] { return shop.Products() }

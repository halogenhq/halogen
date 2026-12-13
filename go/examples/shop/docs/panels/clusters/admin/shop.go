package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// shopProducts and shopCategories are Shop's own resources, as a reader's
// admin package holds them.
func shopProducts() *halogen.Resource[models.Product, models.User] { return shop.Products() }

func shopCategories() *halogen.Resource[models.Category, models.User] { return shop.Categories() }

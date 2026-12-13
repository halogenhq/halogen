package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// shopCategories is Shop's own categories resource, as a reader's admin
// package holds it.
func shopCategories() *halogen.Resource[models.Category, models.User] { return shop.Categories() }

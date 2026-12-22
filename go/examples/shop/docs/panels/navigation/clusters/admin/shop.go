package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// shopProducts and shopCategories are Shop's own resources, as a reader's
// admin package holds them, out of the sidebar group that Shop files them
// under: a cluster's member takes none, and an empty label is no group.
func shopProducts() *halogen.Resource[models.Product, models.User] {
	return shop.Products().NavigationGroup("")
}

func shopCategories() *halogen.Resource[models.Category, models.User] {
	return shop.Categories().NavigationGroup("")
}

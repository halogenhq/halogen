package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// catalog is a group of the sidebar, as Shop's admin package declares it.
const catalog = "Catalog"

// Shop's own declarations, as a reader's admin package holds them.

func shopCategories() *halogen.Resource[models.Category, models.User] { return shop.Categories() }

package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// Shop's own declarations, as a reader's admin package holds them.

func Products() *halogen.Resource[models.Product, models.User] { return shop.Products() }

func Categories() *halogen.Resource[models.Category, models.User] { return shop.Categories() }

func Tags() *halogen.Resource[models.Tag, models.User] { return shop.Tags() }

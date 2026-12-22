package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// catalog is a group of the sidebar, as Shop's admin package declares it.
const catalog = "Catalog"

// Orders is Shop's own resource, as a reader's admin package holds it.
func Orders() *halogen.Resource[models.Order, models.User] { return shop.Orders() }

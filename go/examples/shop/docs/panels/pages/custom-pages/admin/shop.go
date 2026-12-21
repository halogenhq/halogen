package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// Orders is Shop's own orders resource, as a reader's admin package holds
// it.
func Orders() *halogen.Resource[models.Order, models.User] { return shop.Orders() }

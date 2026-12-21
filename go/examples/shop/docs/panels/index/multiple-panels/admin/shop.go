package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// sales is a group of the sidebar, as Shop's admin package declares it.
const sales = "Sales"

// Orders is Shop's own orders resource, as a reader's admin package holds it.
func Orders() *halogen.Resource[models.Order, models.User] { return shop.Orders() }

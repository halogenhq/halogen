package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// MarkSelectedAsShipped is Shop's own bulk action.
type MarkSelectedAsShipped = shop.MarkSelectedAsShipped

// orders is Shop's own orders resource, as a reader's admin package holds it.
func orders() *halogen.Resource[models.Order, models.User] {
	return shop.Orders()
}

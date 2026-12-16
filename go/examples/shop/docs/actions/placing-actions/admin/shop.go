package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// MarkAsShipped is Shop's own action, which the page's orders show beside
// their menu, as a reader's admin package holds both.
type MarkAsShipped = shop.MarkAsShipped

var panels = halogen.For[models.User]()

// orders is Shop's own orders resource, as a reader's admin package holds it.
func orders() *halogen.Resource[models.Order, models.User] {
	return shop.Orders()
}

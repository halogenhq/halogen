package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	shipping "shop/docs/actions/bulk-actions/shipping"
	"shop/models"
)

// MarkSelectedAsShipped is the page's first sample.
type MarkSelectedAsShipped = shipping.MarkSelectedAsShipped

// orders is Shop's own orders resource, as a reader's admin package holds it.
func orders() *halogen.Resource[models.Order, models.User] {
	return shop.Orders()
}

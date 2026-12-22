package admin

import (
	"halogenhq.dev/halogen"

	shop "shop/admin"
	"shop/models"
)

// Orders is Shop's own orders resource, as a reader's admin package holds
// it, which the palette finds by number.
func Orders() *halogen.Resource[models.Order, models.User] {
	return shop.Orders().GloballySearchableAttributes(func(o *models.Order) []any { return []any{&o.Number} })
}

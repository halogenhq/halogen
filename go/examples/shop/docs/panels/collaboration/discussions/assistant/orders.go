// Package assistant holds the orders whose discussion the assistant answers
// in.
package assistant

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ai"

	shop "shop/admin"
	"shop/models"
)

func shopOrders() *halogen.Resource[models.Order, models.User] { return shop.Orders() }

//#region panels/collaboration/assistant

// Orders lets the assistant answer in an order's discussion, from what
// everyone who opens the order sees.
func Orders() *halogen.Resource[models.Order, models.User] {
	return shopOrders().
		Discussions().
		AI(func(o *models.Order) *ai.Access {
			return ai.NewReadAccess().DiscussionFields(&o.Status, &o.ShippingCountry)
		})
}

//#endregion panels/collaboration/assistant

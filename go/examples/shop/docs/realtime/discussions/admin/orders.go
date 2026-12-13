package admin

import (
	"halogenhq.dev/halogen"

	"shop/docs/realtime/discussions/policies"
	"shop/models"
)

//#region realtime/discussions/3

// Orders gives each order a discussion, which the team holds while the
// order is open.
func Orders() *halogen.Resource[models.Order, models.User] {
	return shopOrders().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny:            policies.ViewAnyOrders,
			Create:             policies.CreateOrder,
			Update:             policies.UpdateOrder,
			Delete:             policies.DeleteOrder,
			ShareViews:         policies.ShareOrderViews,
			Discuss:            policies.DiscussOrder,
			ModerateDiscussion: policies.ModerateOrderDiscussion,
		}).
		Discussions()
}

//#endregion realtime/discussions/3

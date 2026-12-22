package admin

//#region users-and-access/policies/discussions
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// DiscussedOrderPolicy also decides who writes in an order's discussion.
func DiscussedOrderPolicy() halogen.Policy[models.Order, models.User] {
	return halogen.Policy[models.Order, models.User]{
		ViewAny:            policies.ViewAnyOrders,
		Create:             policies.CreateOrder,
		Update:             policies.UpdateOrder,
		Delete:             policies.DeleteOrder,
		Discuss:            discuss,
		ModerateDiscussion: func(*models.Order) auth.Ability[models.User] { return adminsOnly() },
	}
}

func discuss(order *models.Order) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if order.Status.IsOpen() {
			return nil
		}

		return auth.Deny("This order's discussion is closed.")
	}
}

//#endregion users-and-access/policies/discussions

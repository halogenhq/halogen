// Package admin holds the samples for docs/users-and-access/policies.md.
package admin

//#region users-and-access/policies/1
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// OrderPolicy adds discussion rules to the team's order permissions.
func OrderPolicy() halogen.Policy[models.Order, models.User] {
	return halogen.Policy[models.Order, models.User]{
		ViewAny:            policies.ViewAnyOrders,
		Create:             policies.CreateOrder,
		Update:             policies.UpdateOrder,
		Delete:             policies.DeleteOrder,
		ShareViews:         policies.ShareOrderViews,
		Discuss:            discuss,
		ModerateDiscussion: moderate,
	}
}

func discuss(order *models.Order) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if !order.Status.IsOpen() {
			return auth.Deny("This order's discussion is closed.")
		}
		return nil
	}
}

func moderate(*models.Order) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

//#endregion users-and-access/policies/1

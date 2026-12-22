// Package admin holds the samples for docs/users-and-access/authorization.md.
package admin

//#region users-and-access/authorization/authorization-1
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// ShipOrder checks whether an order can still ship.
func ShipOrder(order *models.Order) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if order.Status.IsOpen() {
			return nil
		}
		return auth.Deny("Only a pending or processing order ships.")
	}
}

// OrderPolicy lets the team take and edit orders and reserves deletion for admins.
func OrderPolicy() halogen.Policy[models.Order, models.User] {
	return halogen.Policy[models.Order, models.User]{
		ViewAny: policies.ViewAnyOrders,
		Create:  policies.CreateOrder,
		Update:  policies.UpdateOrder,
		Delete: func(*models.Order) auth.Ability[models.User] {
			return func(_ context.Context, user *models.User) error {
				if user.Role == models.RoleAdmin {
					return nil
				}
				return auth.Deny("Only an admin deletes an order.")
			}
		},
	}
}

//#endregion users-and-access/authorization/authorization-1

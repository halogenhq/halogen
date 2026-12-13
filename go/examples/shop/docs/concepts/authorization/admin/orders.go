// Package admin holds the examples for Policies and record scopes.
package admin

//#region concepts/authorization/1
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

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

//#endregion concepts/authorization/1

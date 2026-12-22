// Package admin holds the samples for docs/users/policies.md.
package admin

//#region users-and-access/policies/1
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
)

func everyone() auth.Ability[models.User] {
	return func(context.Context, *models.User) error { return nil }
}

// OrderPolicy lets the whole team take and edit orders, and an admin delete one.
func OrderPolicy() halogen.Policy[models.Order, models.User] {
	return halogen.Policy[models.Order, models.User]{
		ViewAny: everyone,
		Create:  everyone,
		Update:  func(*models.Order) auth.Ability[models.User] { return everyone() },
		Delete:  deleteOrder,
	}
}

func deleteOrder(*models.Order) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin deletes an order.")
	}
}

//#endregion users-and-access/policies/1

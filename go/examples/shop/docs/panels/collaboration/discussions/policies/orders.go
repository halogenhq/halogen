// Package policies holds who discusses an order for
// docs/panels/collaboration.md.
package policies

//#region panels/collaboration/discussions-5
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// DiscussOrder lets the team talk an open order over; a closed order's
// thread is read-only.
func DiscussOrder(order *models.Order) auth.Ability[models.User] {
	return func(context.Context, *models.User) error {
		if order.Status.IsOpen() {
			return nil
		}
		return auth.Deny("A shipped or cancelled order's discussion is closed.")
	}
}

// ModerateOrderDiscussion lets the admins tidy up any message.
func ModerateOrderDiscussion(*models.Order) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

//#endregion panels/collaboration/discussions-5

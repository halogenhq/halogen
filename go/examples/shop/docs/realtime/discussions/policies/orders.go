// Package policies holds who discusses an order, of the Go edition's page
// "Discuss records and pages" (docs/go/realtime/discussions.md).
package policies

//#region realtime/discussions/5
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

//#endregion realtime/discussions/5

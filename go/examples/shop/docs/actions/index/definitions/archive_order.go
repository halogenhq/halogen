package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/action"

	shop "shop/admin"
	"shop/models"
)

// ArchiveOrder is an action that only an admin runs.
type ArchiveOrder struct{ shop.MarkAsShipped }

//#region actions/index/denial-notification

// Definition tells a user who may not archive the order whom to ask.
func (ArchiveOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.AuthorizationNotification().
		AuthorizationMessage("Ask an admin to archive this order.")
}

// Authorize refuses without a message of its own.
func (ArchiveOrder) Authorize(_ context.Context, user *models.User, _ *models.Order) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

//#endregion actions/index/denial-notification

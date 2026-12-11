// Package policies holds the panel's access ability of the Go edition's page
// "Decide who may use a panel" (docs/go/users-and-access/panel-access.md).
package policies

//#region users-and-access/panel-access/1
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewPanel lets the shop's team into the admin panel, beside what each
// resource's policy lets them do there.
func ViewPanel() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin || user.Role == models.RoleStaff)
	}
}

//#endregion users-and-access/panel-access/1

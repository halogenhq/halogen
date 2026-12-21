// Package policies holds the samples for docs/users-and-access/index.md.
package policies

//#region users-and-access/index/panel-access-1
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

//#endregion users-and-access/index/panel-access-1

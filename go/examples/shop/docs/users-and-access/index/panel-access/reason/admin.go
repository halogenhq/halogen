// Package policies holds the samples for docs/users-and-access/index.md.
package policies

//#region users-and-access/index/panel-access-3
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewPanel lets the admins in, and tells anyone else why they can't enter.
func ViewPanel() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role != models.RoleAdmin {
			return auth.Deny("Only an admin may use this panel.")
		}

		return nil
	}
}

//#endregion users-and-access/index/panel-access-3

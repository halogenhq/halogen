// Package policies holds the access ability with a reason of the Go
// edition's page "Decide who may use a panel"
// (docs/go/users-and-access/panel-access.md).
package policies

//#region users-and-access/panel-access/3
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

//#endregion users-and-access/panel-access/3

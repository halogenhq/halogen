// Package policies holds the development access ability of the Go edition's
// page "Decide who may use a panel"
// (docs/go/users-and-access/panel-access.md).
package policies

//#region users-and-access/panel-access/4
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/config"

	"shop/models"
)

// ViewPanel lets in every verified account on a developer's machine and in
// the tests, and nobody in any other environment.
func ViewPanel() auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		env := config.From(ctx).App.Env

		return auth.Allow((env == config.Local || env == config.Testing) && user.EmailVerifiedAt != nil)
	}
}

//#endregion users-and-access/panel-access/4

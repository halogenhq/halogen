// Package policies holds the admin-only access ability of the Go edition's
// page "Install Halogen" (docs/go/getting-started/installation.md).
package policies

//#region getting-started/installation/5
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewPanel lets the shop's admins into the panel.
func ViewPanel() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

//#endregion getting-started/installation/5

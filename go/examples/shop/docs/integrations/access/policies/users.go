// Package policies holds the ability for "Give clients scoped access".
package policies

//#region integrations/access/7
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// RevokeAIAccess lets an admin end any colleague's tokens, such as a
// forgotten one of someone who left.
func RevokeAIAccess(*models.User) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin revokes a colleague's AI access.")
	}
}

//#endregion integrations/access/7

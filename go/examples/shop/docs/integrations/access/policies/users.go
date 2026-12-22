// Package policies holds the ability for "Access Tokens".
package policies

//#region integrations/access/7
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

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

// UserPolicy is what the resource of the users passes to Policy, beside its other abilities.
var UserPolicy = halogen.Policy[models.User, models.User]{RevokeAIAccess: RevokeAIAccess}

//#endregion integrations/access/7

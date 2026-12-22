package admin

//#region users-and-access/mfa/1
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/accounts"

	"shop/models"
)

// AdminFactors asks the admins alone to set up an authenticator app.
func AdminFactors() *accounts.MultiFactorAuthentication {
	return accounts.NewMultiFactorAuthentication().
		App(accounts.NewAppAuthentication().Recoverable()).
		RequiredFor(requiresSecondFactor)
}

func requiresSecondFactor() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

//#endregion users-and-access/mfa/1

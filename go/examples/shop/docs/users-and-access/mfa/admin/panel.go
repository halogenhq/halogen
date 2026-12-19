// Package admin holds the panel that requires a second factor of admins, of
// the Go edition's page "Configure multi-factor authentication"
// (docs/go/users-and-access/mfa.md).
package admin

//#region users-and-access/mfa/1
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

// Panel offers an authenticator app, emailed codes and passkeys, and asks
// admins to set one of them up.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Profile(admin.ProfilePage()).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().
			App(accounts.NewAppAuthentication().Recoverable()).
			Email(accounts.NewEmailAuthentication()).
			Passkeys(accounts.NewPasskeyAuthentication()).
			RequiredFor(requiresSecondFactor))
}

var requiresSecondFactor = ability.New("SecurityPolicy", "requires_multi_factor_authentication", func(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
})

//#endregion users-and-access/mfa/1

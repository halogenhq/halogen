// Package passkeylogin holds the samples for docs/users/multi-factor-authentication.md.
package passkeylogin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

// Panel lets users add passkeys on their profile, and sign in with one from
// the login page.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/mfa/passkey-login
		Profile(admin.ProfilePage()).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().
			Passkeys(accounts.NewPasskeyAuthentication())).
		PasskeyLogin()
	//#endregion users-and-access/mfa/passkey-login
}

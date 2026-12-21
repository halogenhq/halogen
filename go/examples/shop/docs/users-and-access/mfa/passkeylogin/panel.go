// Package passkeylogin holds the panel whose users sign in with a passkey, of
// the page "Configure multi-factor authentication"
// (docs/go/users-and-access/mfa.md).
package passkeylogin

//#region users-and-access/mfa/passkey-login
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
		Profile(admin.ProfilePage()).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().
			Passkeys(accounts.NewPasskeyAuthentication())).
		PasskeyLogin()
}

//#endregion users-and-access/mfa/passkey-login

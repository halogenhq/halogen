// Package admin holds the samples for docs/users/multi-factor-authentication.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

// Panel lets each user turn on codes from an authenticator app.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/mfa/turn-on
		Profile(admin.ProfilePage()).
		MultiFactorAuthentication(accounts.NewMultiFactorAuthentication().
			App(accounts.NewAppAuthentication()))
	//#endregion users-and-access/mfa/turn-on
}

// Package admin holds the samples for docs/users/company-login.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets the team log in with the company's accounts alone.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		//#region users-and-access/company-login/panel
		SocialLogin(accounts.NewProvider("okta").Label("Acme")).
		WithoutPasswordLogin()
	//#endregion users-and-access/company-login/panel
}

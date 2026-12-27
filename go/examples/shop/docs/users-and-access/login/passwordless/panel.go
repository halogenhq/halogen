// Package admin holds a sample for docs/users/login.md.
package admin

import (
	"go.laravel.com/auth/social"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets the team log in with GitHub alone.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		//#region users-and-access/login/without-password-login
		SocialLogin(accounts.NewProvider(social.GitHub)).
		WithoutPasswordLogin()
	//#endregion users-and-access/login/without-password-login
}

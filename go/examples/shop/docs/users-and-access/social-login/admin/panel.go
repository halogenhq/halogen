// Package admin holds the samples for docs/users/social-login.md.
package admin

import (
	"go.laravel.com/auth/social"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets team members sign in with GitHub or Google.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		//#region users-and-access/social-login/1
		SocialLogin(accounts.NewProvider(social.GitHub), accounts.NewProvider(social.Google))
	//#endregion users-and-access/social-login/1
}

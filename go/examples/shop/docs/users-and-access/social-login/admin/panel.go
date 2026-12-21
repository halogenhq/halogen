// Package admin holds the samples for docs/users-and-access/social-login.md.
package admin

//#region users-and-access/social-login/1
import (
	"go.laravel.com/auth/social"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel lets team members sign in with GitHub or Google.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		SocialLogin(accounts.NewProvider(social.GitHub), accounts.NewProvider(social.Google))
}

//#endregion users-and-access/social-login/1

//#region users-and-access/social-login/4

// WorkPanel offers the team's Microsoft and GitLab accounts.
func WorkPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		SocialLogin(
			accounts.NewProvider(social.Microsoft).Label("Shop account").Icon(schema.IconKeyRound),
			accounts.NewProvider("gitlab").Label("GitLab").Scopes("email"),
		)
}

//#endregion users-and-access/social-login/4

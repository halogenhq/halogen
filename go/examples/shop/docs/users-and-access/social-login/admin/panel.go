// Package admin holds the provider choices for "Connect social login".
package admin

//#region users-and-access/social-login/1
import (
	"go.laravel.com/auth/social"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/auth"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets team members sign in with GitHub or Google.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
		SocialLogin(findStaff, auth.NewProvider(social.GitHub), auth.NewProvider(social.Google))
}

//#endregion users-and-access/social-login/1

//#region users-and-access/social-login/4

// WorkPanel offers the team's Microsoft and GitLab accounts.
func WorkPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
		SocialLogin(findStaff,
			auth.NewProvider(social.Microsoft).Label("Shop account").Icon("key-round"),
			auth.NewProvider("gitlab").Label("GitLab").Scopes("email"),
		)
}

//#endregion users-and-access/social-login/4

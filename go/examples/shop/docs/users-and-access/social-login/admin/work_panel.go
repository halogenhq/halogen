package admin

import (
	"go.laravel.com/auth/social"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// WorkPanel offers the team's Microsoft and GitLab accounts.
func WorkPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		//#region users-and-access/social-login/4
		SocialLogin(
			accounts.NewProvider(social.Microsoft).Label("Shop account").Icon(schema.IconKeyRound),
			accounts.NewProvider("gitlab").Label("GitLab").Scopes("read_user"),
		)
	//#endregion users-and-access/social-login/4
}

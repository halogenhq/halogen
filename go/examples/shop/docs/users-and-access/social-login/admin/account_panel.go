package admin

import (
	"net/url"

	"go.laravel.com/auth/social"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// AccountPanel asks each time which Google account logs in.
func AccountPanel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		//#region users-and-access/social-login/parameters
		SocialLogin(accounts.NewProvider(social.Google).
			Params(url.Values{"prompt": {"select_account"}}))
	//#endregion users-and-access/social-login/parameters
}

// Package bootstrap holds a sample for docs/users/company-login.md.
package bootstrap

//#region users-and-access/company-login/provider
import (
	laravel "go.laravel.com"
	"go.laravel.com/auth/social"
)

// Options registers the company's provider.
func Options() laravel.Options {
	return laravel.Options{
		Register: func(app *laravel.Registrar) error {
			app.SocialProvider("okta", social.OAuth2{
				AuthorizeURL: "https://acme.okta.com/oauth2/v1/authorize",
				TokenURL:     "https://acme.okta.com/oauth2/v1/token",
				Scopes:       []string{"openid", "profile", "email", "groups"},
				ClientID:     app.Env().String("OKTA_CLIENT_ID"),
				ClientSecret: app.Env().String("OKTA_CLIENT_SECRET"),
				User:         social.UserInfo("https://acme.okta.com/oauth2/v1/userinfo"),
			})

			return nil
		},
	}
}

//#endregion users-and-access/company-login/provider

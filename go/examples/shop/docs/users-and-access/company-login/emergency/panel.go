// Package admin holds a sample for docs/users/company-login.md.
package admin

//#region users-and-access/company-login/emergency
import (
	"os"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel takes passwords only while ADMIN_PASSWORD_LOGIN is true.
func Panel() *halogen.Panel[models.User] {
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		SocialLogin(accounts.NewProvider("okta").Label("Acme"))

	if os.Getenv("ADMIN_PASSWORD_LOGIN") == "true" {
		return panel
	}

	return panel.WithoutPasswordLogin()
}

//#endregion users-and-access/company-login/emergency

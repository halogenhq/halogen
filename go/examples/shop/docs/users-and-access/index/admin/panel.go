// Package admin holds the panel for "Users and access".
package admin

//#region users-and-access/index/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/models"
	"shop/policies"
)

// Panel lets team members reset a forgotten password and edit their profile.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).PasswordReset().Profile(admin.ProfilePage())
}

//#endregion users-and-access/index/1

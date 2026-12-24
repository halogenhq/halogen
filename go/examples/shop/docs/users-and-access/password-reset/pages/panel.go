package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets the team recover a password on pages of its own.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/password-reset/password-reset-pages
		PasswordResetPages(ForgotPassword(), NewPassword())
	//#endregion users-and-access/password-reset/password-reset-pages
}

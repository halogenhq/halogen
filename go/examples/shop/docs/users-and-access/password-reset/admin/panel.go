// Package admin holds the samples for docs/users/password-reset.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets team members recover access from the login page.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/password-reset/password-reset
		PasswordReset()
	//#endregion users-and-access/password-reset/password-reset
}

// Package admin holds the samples for docs/users-and-access/registration.md.
package admin

//#region users-and-access/registration/password-reset-1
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
		PasswordReset()
}

//#endregion users-and-access/registration/password-reset-1

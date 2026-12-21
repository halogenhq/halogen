// Package admin holds the samples for docs/users-and-access/registration.md.
package admin

//#region users-and-access/registration/email-verification-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel at /admin, which keeps a member who hasn't
// verified their address on its prompt.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).
		PasswordReset().
		EmailVerification()
}

//#endregion users-and-access/registration/email-verification-1

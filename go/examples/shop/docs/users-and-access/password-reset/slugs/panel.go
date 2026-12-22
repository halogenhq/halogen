// Package admin holds the samples for docs/users/password-reset.md.
package admin

//#region users-and-access/password-reset/route-slugs
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel serves the reset pages at paths of its own.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		PasswordReset().
		RequestPasswordResetRouteSlug("lost-password").
		ResetPasswordRouteSlug("new-password")
}

//#endregion users-and-access/password-reset/route-slugs

// Package admin holds the samples for docs/users/registration.md.
package admin

//#region users-and-access/registration/registration-route-slug
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets colleagues sign up at /admin/join.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Registration(RegisterPage()).
		RegistrationRouteSlug("join")
}

//#endregion users-and-access/registration/registration-route-slug

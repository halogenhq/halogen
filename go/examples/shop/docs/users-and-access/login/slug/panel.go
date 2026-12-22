// Package admin holds the samples for docs/users/login.md.
package admin

//#region users-and-access/login/login-route-slug
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel logs the team in at /admin/sign-in.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		LoginRouteSlug("sign-in")
}

//#endregion users-and-access/login/login-route-slug

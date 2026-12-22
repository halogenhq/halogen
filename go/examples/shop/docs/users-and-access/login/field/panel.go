// Package admin holds the samples for docs/users/login.md.
package admin

//#region users-and-access/login/login-field
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel logs the team in by their username.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		LoginField("username")
}

//#endregion users-and-access/login/login-field

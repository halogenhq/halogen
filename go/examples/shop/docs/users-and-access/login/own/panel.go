// Package admin holds the samples for docs/users/login.md.
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel sends guests to the application's own login page.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/login/without-login
		WithoutLogin()
	//#endregion users-and-access/login/without-login
}

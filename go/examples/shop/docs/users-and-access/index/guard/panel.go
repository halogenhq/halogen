// Package admin holds the panel for "Using another guard".
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/docs/users-and-access/index/guard/guards"
	"shop/models"
	"shop/policies"
)

// Panel logs in the employees that the company's sign-on lets in.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/index/guard-2
		Guard(guards.SignOn).
		WithoutLogin()
	//#endregion users-and-access/index/guard-2
}

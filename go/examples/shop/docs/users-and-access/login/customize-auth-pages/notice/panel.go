package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel logs the team in through a page of its own.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region users-and-access/login/customize-auth-pages-2
		Login(TeamLogin())
	//#endregion users-and-access/login/customize-auth-pages-2
}

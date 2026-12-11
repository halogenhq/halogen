// Package admin holds the panel of the Go edition's page "Decide who may use
// a panel" (docs/go/users-and-access/panel-access.md).
package admin

//#region users-and-access/panel-access/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel at /admin, which lets in the users whom
// policies.ViewPanel admits.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New())
}

//#endregion users-and-access/panel-access/2

// Package admin holds the samples for docs/users-and-access/index.md.
package admin

//#region users-and-access/index/panel-access-2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel returns the shop's panel at /admin, which lets in the users whom
// policies.ViewPanel admits.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New())
}

//#endregion users-and-access/index/panel-access-2

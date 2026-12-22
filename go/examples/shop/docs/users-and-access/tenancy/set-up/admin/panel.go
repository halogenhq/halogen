// Package admin holds the samples for docs/users/tenancy.md.
package admin

//#region users-and-access/tenancy/set-up-2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel serves each store under its slug.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("shops", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Store]()
}

//#endregion users-and-access/tenancy/set-up-2

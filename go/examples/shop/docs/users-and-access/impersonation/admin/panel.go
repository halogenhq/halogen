package admin

//#region users-and-access/impersonation/panel
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel lets an admin act as a colleague.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Impersonation().
		Resources(Team())
}

//#endregion users-and-access/impersonation/panel

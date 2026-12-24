package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel keeps the team's discussions and tells them by notification who
// mentioned or answered them.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/collaboration/discussions-1
		DatabaseNotifications(Notifications).
		Discussions(Discussions).
		Broadcasting()
	//#endregion panels/collaboration/discussions-1
}

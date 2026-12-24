package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Panel broadcasts its writes and keeps the collaborative fields' drafts.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/collaboration/2
		Broadcasting().
		CollaborationDrafts(CollaborationDrafts)
	//#endregion panels/collaboration/2
}

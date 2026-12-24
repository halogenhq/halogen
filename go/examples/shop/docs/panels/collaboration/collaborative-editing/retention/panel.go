// Package admin holds the panel that keeps its drafts a week for
// docs/panels/collaboration.md.
package admin

import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	collaborative "shop/docs/panels/collaboration/collaborative-editing/admin"
	"shop/models"
	"shop/policies"
)

// Panel prunes a draft left idle for a week.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region panels/collaboration/4
		Broadcasting().
		CollaborationDrafts(collaborative.CollaborationDrafts).
		CollaborationDraftRetention(7 * 24 * time.Hour)
	//#endregion panels/collaboration/4
}

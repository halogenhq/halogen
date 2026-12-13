// Package admin holds the panel that keeps its drafts a week, of the Go
// edition's page "Write rich text together"
// (docs/go/realtime/collaborative-editing.md).
package admin

import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	collaborative "shop/docs/realtime/collaborative-editing/admin"
	"shop/models"
	"shop/policies"
)

//#region realtime/collaborative-editing/4

// Panel prunes a draft left idle for a week.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Broadcasting().
		CollaborationDrafts(collaborative.CollaborationDrafts).
		CollaborationDraftRetention(7 * 24 * time.Hour)
}

//#endregion realtime/collaborative-editing/4

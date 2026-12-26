// Package admin holds the panel that says how long it keeps what it stores
// about people, for docs/production/personal-data.md.
package admin

import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/activitylog"
	"halogenhq.dev/halogen/collaboration"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

var (
	activityLog = activitylog.New[models.User]("activity_log")
	drafts      = collaboration.New("halogen_collaboration_drafts")
)

// Panel keeps its log for a year, its drafts for a week and its files for two
// days.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		Broadcasting().
		//#region production/personal-data/periods
		ActivityLog(activityLog).
		ActivityLogRetention(365 * 24 * time.Hour).
		CollaborationDrafts(drafts).
		CollaborationDraftRetention(7 * 24 * time.Hour).
		ExportsRetention(2 * 24 * time.Hour)
	//#endregion production/personal-data/periods
}

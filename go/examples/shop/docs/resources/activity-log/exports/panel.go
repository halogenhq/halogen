// Package admin holds the panel whose admins export the Activity page, of the
// page "Activity Log" (docs/resources/activity-log.md).
package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	activity "shop/docs/resources/activity-log/admin"
	"shop/docs/resources/activity-log/policies"
	"shop/models"
)

// ActivityLog is the panel's activity log, as the reader's admin package
// holds it.
var ActivityLog = activity.ActivityLog

// Panel lets the admins export the Activity page.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region resources/activity-log/export
		ActivityLog(ActivityLog).
		ActivityLogPage(policies.ViewActivity).
		ActivityLogExport(policies.ExportActivity)
	//#endregion resources/activity-log/export
}

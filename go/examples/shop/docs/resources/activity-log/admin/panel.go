package admin

import (
	"time"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/docs/resources/activity-log/policies"
	"shop/models"
)

// Panel keeps a year of the team's history, which the admins read on the
// Activity page.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		//#region resources/activity-log/2
		ActivityLog(ActivityLog).
		ActivityLogPage(policies.ViewActivity).
		ActivityLogRetention(365 * 24 * time.Hour)
	//#endregion resources/activity-log/2
}

// Package admin holds the activity log, its panel and its queued entry, of
// the Go edition's page "Keep an activity log"
// (docs/go/resources/activity-log.md).
package admin

//#region resources/activity-log/1
import (
	"halogenhq.dev/halogen/activitylog"

	"shop/models"
)

// ActivityLog keeps the history of the panel's writes in the activity_log
// table.
var ActivityLog = activitylog.New[models.User]("activity_log")

//#endregion resources/activity-log/1

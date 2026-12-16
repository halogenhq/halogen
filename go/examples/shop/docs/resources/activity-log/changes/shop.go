// Package admin holds the panel whose My changes item opens the member's
// own entries, of the Go edition's page "Keep an activity log"
// (docs/go/resources/activity-log.md).
package admin

import activity "shop/docs/resources/activity-log/admin"

// ActivityLog is the panel's activity log, as the reader's admin package
// holds it.
var ActivityLog = activity.ActivityLog

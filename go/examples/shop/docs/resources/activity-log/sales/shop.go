// Package admin holds the panel whose Activity item stands third under
// Sales, of the Go edition's page "Keep an activity log"
// (docs/go/resources/activity-log.md).
package admin

import activity "shop/docs/resources/activity-log/admin"

// ActivityLog is the panel's activity log, as the reader's admin package
// holds it.
var ActivityLog = activity.ActivityLog

// The group of the sidebar that holds the orders and the customers.
const sales = "Sales"

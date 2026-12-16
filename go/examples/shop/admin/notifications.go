package admin

import "halogenhq.dev/halogen/databasenotifications"

// Notifications is the team's notifications, kept in the notifications table,
// which the panel shows under its bell, such as a product that runs low.
var Notifications = databasenotifications.New("notifications")

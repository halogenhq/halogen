package admin

import "halogenhq.dev/halogen/databasenotifications"

// Notifications is the staff's notifications, kept in the notifications
// table, which the application lists among its packages and the panel shows
// under its bell: a writer learns there that an editor published their post.
var Notifications = databasenotifications.New("notifications")

// Package notifications holds the notifications for
// docs/panels/notifications.md.
package notifications

//#region panels/notifications/reference-1
import "halogenhq.dev/halogen"

// SavedNotification tells the user that their change is saved.
func SavedNotification() *halogen.Notification {
	return halogen.NewNotification("Saved.")
}

//#endregion panels/notifications/reference-1

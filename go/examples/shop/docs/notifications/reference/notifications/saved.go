// Package notifications holds the notifications of the Go edition's page
// "Notification options" (docs/go/notifications/reference.md).
package notifications

//#region notifications/reference/1
import "halogenhq.dev/halogen"

// SavedNotification tells the user that their change is saved.
func SavedNotification() *halogen.Notification {
	return halogen.NewNotification("Saved.")
}

//#endregion notifications/reference/1

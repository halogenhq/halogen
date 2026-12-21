package notifications

//#region panels/notifications/reference-13
import (
	"time"

	"halogenhq.dev/halogen"
)

// SavedForTenSecondsNotification tells the user that their change is saved,
// for ten seconds.
func SavedForTenSecondsNotification() *halogen.Notification {
	return halogen.NewNotification("Saved.").Duration(10 * time.Second)
}

//#endregion panels/notifications/reference-13

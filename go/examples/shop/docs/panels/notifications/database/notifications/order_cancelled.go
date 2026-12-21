// Package notifications holds the application's notification for
// docs/panels/notifications.md.
package notifications

//#region panels/notifications/database-8
import (
	"go.laravel.com/notification"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrderCancelled tells a member of the team that Order was cancelled.
type OrderCancelled struct {
	Order models.Order
}

// Messages returns the message that user's notifications keep.
func (n OrderCancelled) Messages(user *models.User) (notification.Messages, error) {
	return halogen.NewNotification("Order #" + n.Order.Number + " was cancelled").
		Status(schema.StatusDanger).
		Messages(user)
}

//#endregion panels/notifications/database-8

//#region panels/notifications/database-9

// CancelledNotification is order #10263's notice, as the bell stores it.
func CancelledNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 was cancelled").Status(schema.StatusDanger)
}

//#endregion panels/notifications/database-9

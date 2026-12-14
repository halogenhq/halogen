// Package notifications holds the application's notification of the Go
// edition's page "Keep database notifications"
// (docs/go/notifications/database.md) that stores Halogen's message.
package notifications

//#region notifications/database/8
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

//#endregion notifications/database/8

//#region notifications/database/9

// CancelledNotification is order #10263's notice, as the bell stores it.
func CancelledNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 was cancelled").Status(schema.StatusDanger)
}

//#endregion notifications/database/9

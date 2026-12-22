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

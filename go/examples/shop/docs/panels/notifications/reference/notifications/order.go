package notifications

//#region panels/notifications/reference-9
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// OrderNotification announces an order, with a link to it and a button that
// closes the toast.
func OrderNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 created").
		Status(schema.StatusSuccess).
		Actions(
			halogen.NewNotificationAction("View order").URL("/admin/orders/10263"),
			halogen.NewNotificationAction("Dismiss").Button().Close(),
		)
}

//#endregion panels/notifications/reference-9

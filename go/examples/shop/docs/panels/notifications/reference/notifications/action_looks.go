package notifications

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// RefundNotification offers a button and an icon under the message.
func RefundNotification() *halogen.Notification {
	//#region panels/notifications/action-looks
	return halogen.NewNotification("Order #10263 was cancelled").Actions(
		halogen.NewNotificationAction("Refund").
			URL("/admin/orders/10263/edit").
			Button(),
		halogen.NewNotificationAction("Print").
			URL("/admin/orders/10263/print").
			OpenURLInNewTab().
			Icon(schema.IconPrinter).
			IconButton().
			Color(schema.ColorPrimary).
			Tooltip("Print the order"),
	)
	//#endregion panels/notifications/action-looks
}

// ReviewNotification marks itself read or unread from its actions.
func ReviewNotification() *halogen.Notification {
	//#region panels/notifications/mark-actions
	return halogen.NewNotification("Order #10263 needs a second look").Actions(
		halogen.NewNotificationAction("Open order").URL("/admin/orders/10263").MarkAsRead(),
		halogen.NewNotificationAction("Later").MarkAsUnread().Close(),
	)
	//#endregion panels/notifications/mark-actions
}

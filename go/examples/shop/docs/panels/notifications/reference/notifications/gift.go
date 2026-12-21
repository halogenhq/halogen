package notifications

//#region panels/notifications/reference-6
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// GiftNotification points out an order that asks for gift wrap.
func GiftNotification() *halogen.Notification {
	return halogen.NewNotification("Gift order").
		MarkdownBody("Order **#10263** asks for gift wrap.").
		Status(schema.StatusInfo).
		Color(schema.ColorInfo)
}

//#endregion panels/notifications/reference-6

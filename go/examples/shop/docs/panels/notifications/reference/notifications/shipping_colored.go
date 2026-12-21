package notifications

//#region panels/notifications/reference-8
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// ColoredShippingNotification shows the truck in the panel's primary color.
func ColoredShippingNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 shipped").
		Icon(schema.IconTruck).
		IconColor(schema.ColorPrimary)
}

//#endregion panels/notifications/reference-8

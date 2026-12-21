package notifications

//#region panels/notifications/reference-4
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// ShippingFailedNotification reports an order that didn't ship.
func ShippingFailedNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 could not be shipped").Status(schema.StatusDanger)
}

//#endregion panels/notifications/reference-4

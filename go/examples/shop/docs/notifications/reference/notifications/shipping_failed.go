package notifications

//#region notifications/reference/4
import "halogenhq.dev/halogen"

// ShippingFailedNotification reports an order that didn't ship.
func ShippingFailedNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 could not be shipped").Status(halogen.StatusDanger)
}

//#endregion notifications/reference/4

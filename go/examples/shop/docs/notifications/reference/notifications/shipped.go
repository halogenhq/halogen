package notifications

//#region notifications/reference/2
import "halogenhq.dev/halogen"

// ShippedNotification confirms that an order left the warehouse.
func ShippedNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 shipped.").Status(halogen.StatusSuccess)
}

//#endregion notifications/reference/2

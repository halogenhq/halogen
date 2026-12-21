package notifications

//#region panels/notifications/reference-2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// ShippedNotification confirms that an order left the warehouse.
func ShippedNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 shipped.").Status(schema.StatusSuccess)
}

//#endregion panels/notifications/reference-2

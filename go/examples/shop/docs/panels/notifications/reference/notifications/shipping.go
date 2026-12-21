package notifications

//#region panels/notifications/reference-7
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// ShippingNotification shows a truck beside the shipped order.
func ShippingNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 shipped").Icon(schema.IconTruck)
}

//#endregion panels/notifications/reference-7

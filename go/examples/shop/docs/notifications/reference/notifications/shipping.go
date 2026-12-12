package notifications

//#region notifications/reference/7
import "halogenhq.dev/halogen"

// ShippingNotification shows a truck beside the shipped order.
func ShippingNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 shipped").Icon("truck")
}

//#endregion notifications/reference/7

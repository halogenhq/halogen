package notifications

//#region notifications/reference/3
import "halogenhq.dev/halogen"

// OutOfStockNotification warns that a product on sale has no stock left.
func OutOfStockNotification() *halogen.Notification {
	return halogen.NewNotification("Pulse Sport Earbuds is out of stock").Status(halogen.StatusWarning)
}

//#endregion notifications/reference/3

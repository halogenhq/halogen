package notifications

//#region panels/notifications/reference-3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// OutOfStockNotification warns that a product on sale has no stock left.
func OutOfStockNotification() *halogen.Notification {
	return halogen.NewNotification("Pulse Sport Earbuds is out of stock").Status(schema.StatusWarning)
}

//#endregion panels/notifications/reference-3

package notifications

//#region notifications/reference/12
import "halogenhq.dev/halogen"

// PriceListNotification offers the price list until the user closes it.
func PriceListNotification() *halogen.Notification {
	return halogen.NewNotification("Price list ready").
		Status(halogen.StatusSuccess).
		Persistent().
		Actions(halogen.NewNotificationAction("Download").URL("/admin/price-list.csv"))
}

//#endregion notifications/reference/12

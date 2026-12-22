package notifications

//#region panels/notifications/reference-12
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// PriceListNotification offers the price list until the user closes it.
func PriceListNotification() *halogen.Notification {
	return halogen.NewNotification("Price list ready").
		Status(schema.StatusSuccess).
		Persistent().
		Actions(halogen.NewNotificationAction("Download").URL("/admin/price-list.csv"))
}

//#endregion panels/notifications/reference-12

package notifications

//#region panels/notifications/reference-5
import "halogenhq.dev/halogen"

// StockNotification tells what a delivery added to the stock.
func StockNotification() *halogen.Notification {
	return halogen.NewNotification("Stock received").
		Body("Added 20 units of Pulse Sport Earbuds.")
}

//#endregion panels/notifications/reference-5

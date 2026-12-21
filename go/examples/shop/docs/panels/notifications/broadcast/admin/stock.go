package admin

//#region panels/notifications/broadcast-2
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// TellLowStock tells admin that product has five units or fewer left, at
// once and in their bell. The product's edit URL is the panel's, so ctx
// carries a request of the panel, such as an action's run.
func TellLowStock(ctx context.Context, admin *models.User, product *models.Product) error {
	url, err := Products().EditURL(ctx, product)
	if err != nil {
		return err
	}
	low := halogen.NewNotification(product.Name + " is running low").
		Body(fmt.Sprintf("%d left in stock.", product.Stock)).
		Status(schema.StatusWarning).
		Icon(schema.IconPackage).
		Actions(halogen.NewNotificationAction("Restock").URL(url).MarkAsRead())
	if err := low.SendToDatabase(ctx, admin); err != nil {
		return err
	}

	return low.Broadcast(ctx, admin)
}

//#endregion panels/notifications/broadcast-2

//#region panels/notifications/broadcast-3

// LowStockNotification is the alert for the earbuds, as a connected page
// shows it.
func LowStockNotification() *halogen.Notification {
	return halogen.NewNotification("Pulse Sport Earbuds is running low").
		Body("5 left in stock.").
		Status(schema.StatusWarning).
		Icon(schema.IconPackage).
		Actions(
			halogen.NewNotificationAction("Restock").
				URL("/admin/products/pulse-sport-earbuds/edit").
				MarkAsRead(),
		)
}

//#endregion panels/notifications/broadcast-3

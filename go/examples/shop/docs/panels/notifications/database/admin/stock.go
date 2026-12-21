package admin

//#region panels/notifications/database-4
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// TellLowStock tells admin that product has five units or fewer left. The
// product's edit URL is the panel's, so ctx carries a request of the panel,
// such as an action's run.
func TellLowStock(ctx context.Context, admin *models.User, product *models.Product) error {
	url, err := Products().EditURL(ctx, product)
	if err != nil {
		return err
	}

	return halogen.NewNotification(product.Name+" is running low").
		Body(fmt.Sprintf("%d left in stock.", product.Stock)).
		Status(schema.StatusWarning).
		Icon(schema.IconPackage).
		Actions(halogen.NewNotificationAction("Restock").URL(url).MarkAsRead()).
		SendToDatabase(ctx, admin)
}

//#endregion panels/notifications/database-4

//#region panels/notifications/database-5

// LowStockNotification is the alert for the earbuds, as the bell stores it.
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

//#endregion panels/notifications/database-5

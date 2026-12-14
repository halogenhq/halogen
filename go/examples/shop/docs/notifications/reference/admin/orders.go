// Package admin holds the notification that offers to ship a new order, of
// the Go edition's page "Notification options"
// (docs/go/notifications/reference.md).
package admin

//#region notifications/reference/10
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OfferShipping tells the user that order arrived, with a button that ships
// it through the orders' MarkAsShipped.
func OfferShipping(ctx context.Context, order *models.Order) error {
	ship, err := Orders().RunURL[MarkAsShipped](ctx, order)
	if err != nil {
		return err
	}

	return halogen.NewNotification("Order #" + order.Number + " created").
		Status(schema.StatusSuccess).
		Actions(halogen.NewNotificationAction("Ship now").Button().RunURL(ship).Close()).
		Send(ctx)
}

//#endregion notifications/reference/10

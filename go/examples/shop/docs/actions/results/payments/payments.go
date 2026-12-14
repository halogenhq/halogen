// Package payments holds the paid order's toast of the Go edition's page
// "Return an action's result" (docs/go/actions/results.md).
package payments

//#region actions/results/2
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/admin"
	"shop/models"
)

// PaymentCleared tells the user that order is paid, with a button that
// ships it from orders, the panel's orders resource.
func PaymentCleared(ctx context.Context, orders *halogen.Resource[models.Order, models.User], order *models.Order) error {
	ship, err := orders.RunURL[admin.MarkAsShipped](ctx, order)
	if err != nil {
		return err
	}

	return halogen.NewNotification("Order #" + order.Number + " is paid").
		Status(schema.StatusSuccess).
		Actions(halogen.NewNotificationAction("Mark as shipped").Button().RunURL(ship).Close()).
		Send(ctx)
}

//#endregion actions/results/2

// Package admin holds the links of the Go edition's page "Link to pages and
// actions" (docs/go/resources/linking.md).
package admin

//#region resources/linking/1
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// AboutOrder gives notification a link to order's edit page in orders, the
// panel's resource, in the panel of the request on ctx.
func AboutOrder(ctx context.Context, orders *halogen.Resource[models.Order, models.User], notification *halogen.Notification, order *models.Order) (*halogen.Notification, error) {
	url, err := orders.EditURL(ctx, order)
	if err != nil {
		return nil, err
	}

	return notification.
		Body("Order #" + order.Number).
		Status(schema.StatusInfo).
		Icon(schema.IconShoppingCart).
		Actions(halogen.NewNotificationAction("Open the order").URL(url).MarkAsRead()), nil
}

//#endregion resources/linking/1

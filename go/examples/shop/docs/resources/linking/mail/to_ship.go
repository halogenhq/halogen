// Package mail holds the shipping link of the Go edition's page "Link to
// pages and actions" (docs/go/resources/linking.md).
package mail

//#region resources/linking/4
import (
	"context"

	"halogenhq.dev/halogen"

	"shop/admin"
	"shop/models"
)

// ShipLink opens the modal that ships order from its row of the orders
// list.
func ShipLink(ctx context.Context, orders *halogen.Resource[models.Order, models.User], order *models.Order) (string, error) {
	return orders.ActionURL[admin.MarkAsShipped](ctx, order)
}

//#endregion resources/linking/4

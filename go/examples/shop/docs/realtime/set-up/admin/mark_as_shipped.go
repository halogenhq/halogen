package admin

//#region realtime/set-up/5
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// TellShipped tells the admin who took the order that it left the
// warehouse.
func TellShipped(ctx context.Context, order *models.Order, admin *models.User) error {
	return halogen.NewNotification("Order #"+order.Number+" shipped").
		Status(schema.StatusSuccess).
		Broadcast(ctx, admin)
}

//#endregion realtime/set-up/5

// Package listeners holds the write event's listener of the Go edition's
// page "The life of a write" (docs/go/concepts/writes.md).
package listeners

//#region concepts/writes/2
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	"shop/models"
)

// RestockCancelledOrder puts a cancelled order's items back on the shelf,
// with the save that cancels it. List it with
// laravel.ListenAtDispatch(listeners.RestockCancelledOrder), so that it runs
// in the save's transaction.
func RestockCancelledOrder(ctx context.Context, e halogen.RecordUpdated) error {
	status, changed := e.Change("status")
	if e.Resource != "orders" || !changed || string(status.New) != `"cancelled"` {
		return nil
	}
	order, err := model.Query[models.Order]().WhereEq("number", e.Key).First(ctx)
	if err != nil {
		return err
	}
	items, err := model.Query[models.OrderItem]().WhereEq("order_id", order.ID).Get(ctx)
	if err != nil {
		return err
	}
	for _, item := range items {
		restocked := model.Query[models.Product]().WhereEq("id", item.ProductID)
		if _, err := restocked.Increment(ctx, "stock", int64(item.Quantity)); err != nil {
			return err
		}
	}

	return nil
}

//#endregion concepts/writes/2

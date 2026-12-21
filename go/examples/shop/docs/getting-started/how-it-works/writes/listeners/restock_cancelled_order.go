// Package listeners holds the write event's listener of the page "The life of
// a write" (docs/getting-started/how-it-works.md).
package listeners

//#region getting-started/how-it-works/writes-2
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"

	"shop/models"
)

// RestockCancelledOrder puts a cancelled order's items back on the shelf,
// with the save that cancels it. List it with
// laravel.ListenAtDispatch(listeners.RestockCancelledOrder), so that it runs
// in the save's transaction. The event's Key is the order's ID.
func RestockCancelledOrder(ctx context.Context, e halogen.RecordUpdated) error {
	status, changed := e.Change("status")
	if e.Resource != "orders" || !changed || string(status.New) != `"cancelled"` {
		return nil
	}
	items, err := model.Query[models.OrderItem]().WhereEq("order_id", e.Key).Get(ctx)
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

//#endregion getting-started/how-it-works/writes-2

package admin

//#region actions/results/undo-2
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"

	"shop/models"
	"shop/policies"
)

// CancelOrder releases the stock reserved for a pending order.
type CancelOrder struct{}

// Definition offers cancellation on pending orders.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.VisibleFunc(func(o *models.Order) bool { return o.Status == models.OrderStatusPending })
}

// Authorize limits cancellation to pending orders the user may edit.
func (CancelOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	if order.Status != models.OrderStatusPending {
		return auth.Deny("Only a pending order can be cancelled.")
	}
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle returns the items and offers to reopen the order.
func (CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := changeOrder(ctx, order, models.OrderStatusCancelled); err != nil {
		return nil, err
	}
	return action.Success("Order cancelled.").Undo[ReopenOrder](), nil
}

// ReopenOrder reserves the stock again.
type ReopenOrder struct{}

// Definition offers Reopen on cancelled orders.
func (ReopenOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Reopen").VisibleFunc(func(o *models.Order) bool {
		return o.Status == models.OrderStatusCancelled
	})
}

// Authorize checks the order again when the user chooses Reopen.
func (ReopenOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	if order.Status != models.OrderStatusCancelled {
		return auth.Deny("Only a cancelled order can be reopened.")
	}
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle puts the order back in the pending queue.
func (ReopenOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := changeOrder(ctx, order, models.OrderStatusPending); err != nil {
		return nil, err
	}
	return action.Success("Order reopened."), nil
}

func changeOrder(ctx context.Context, order *models.Order, status models.OrderStatus) error {
	current, err := model.Query[models.Order]().WhereEq("id", order.ID).LockForUpdate().First(ctx)
	if err != nil {
		return err
	}
	if current.Status != order.Status {
		return auth.Deny("The order changed. Check its status.")
	}
	items, err := model.Query[models.OrderItem]().WhereEq("order_id", order.ID).OrderBy("product_id").Get(ctx)
	if err != nil {
		return err
	}
	for _, item := range items {
		product, err := model.Query[models.Product]().WhereEq("id", item.ProductID).LockForUpdate().First(ctx)
		if err != nil {
			return err
		}
		units := int(item.Quantity)
		if status == models.OrderStatusPending {
			units = -units
		}
		if product.Stock+units < 0 {
			return auth.Deny("There isn't enough stock to reopen this order.")
		}
		if err := model.Update(ctx, &product, db.Values{"stock": product.Stock + units}); err != nil {
			return err
		}
	}
	return model.Update(ctx, order, db.Values{"status": status})
}

//#endregion actions/results/undo-2

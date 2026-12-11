// Package admin holds the cancel action that every resource of the orders
// lists, of the Go edition's page "Write an action"
// (docs/go/actions/write-an-action.md).
package admin

//#region actions/write-an-action/4
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"

	"shop/models"
	"shop/policies"
)

// CancelOrder calls off an order that hasn't left the warehouse, from any
// resource of the orders.
type CancelOrder struct{}

// Definition shows the action on the open orders.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.VisibleFunc(func(order *models.Order) bool { return order.Status.IsOpen() })
}

// Authorize lets those who may change the order cancel it.
func (CancelOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle cancels order.
func (CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled}); err != nil {
		return nil, err
	}

	return action.Success("Order cancelled."), nil
}

//#endregion actions/write-an-action/4

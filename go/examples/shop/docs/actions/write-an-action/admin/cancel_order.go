// Package admin holds the cancel action of the Go edition's page "Write an
// action" (docs/go/actions/write-an-action.md), and the orders' resource
// that lists it.
package admin

//#region actions/write-an-action/2
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// CancelOrder calls off an order that hasn't left the warehouse.
type CancelOrder struct{}

// Definition shows the action in red on the open orders, and asks the user
// to confirm.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconCircleX).
		Color(schema.ColorDanger).
		RequiresConfirmation().
		ModalDescription("The customer gets no parcel, and the order leaves the open tabs.").
		VisibleFunc(func(order *models.Order) bool { return order.Status.IsOpen() })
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

	return action.Success("Order #" + order.Number + " cancelled."), nil
}

//#endregion actions/write-an-action/2

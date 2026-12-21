// Package admin holds the action samples for docs/actions/modals.md.
package admin

//#region actions/modals/confirmation-1
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// CancelOrder cancels an open order before dispatch.
type CancelOrder struct{}

// Definition describes the effect of cancelling.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconCircleX).Color(schema.ColorDanger).
		RequiresConfirmation().
		ModalDescription("The customer gets no parcel, and the order leaves the open tabs.").
		ModalSubmitActionLabel("Cancel the order").
		VisibleFunc(func(order *models.Order) bool { return order.Status.IsOpen() })
}

// Authorize checks whether the team member can change this order.
func (CancelOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle closes the order.
func (CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled}); err != nil {
		return nil, err
	}
	return action.Success("Order #" + order.Number + " cancelled."), nil
}

//#endregion actions/modals/confirmation-1

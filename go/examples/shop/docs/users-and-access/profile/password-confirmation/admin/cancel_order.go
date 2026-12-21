// Package admin holds the samples for docs/users-and-access/profile.md.
package admin

//#region users-and-access/profile/password-confirmation-1
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// CancelOrder closes an order before it ships.
type CancelOrder struct{}

// Definition asks for consent and a recent identity check.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconCircleX).Color(schema.ColorDanger).
		RequiresConfirmation().ModalDescription("The order will be marked as cancelled.").
		RequiresPasswordConfirmation()
}

// Authorize reserves cancellation for admins working on open orders.
func (CancelOrder) Authorize(_ context.Context, user *models.User, order *models.Order) error {
	if user.Role != models.RoleAdmin || !order.Status.IsOpen() {
		return auth.Deny("Only an admin can cancel an open order.")
	}
	return nil
}

// Handle records the cancellation.
func (CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled}); err != nil {
		return nil, err
	}
	return action.Success("Order #" + order.Number + " cancelled."), nil
}

//#endregion users-and-access/profile/password-confirmation-1

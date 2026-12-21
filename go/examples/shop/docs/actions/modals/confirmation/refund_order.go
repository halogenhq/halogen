package admin

//#region actions/modals/confirmation-4
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// RefundOrder records a refund issued by the store.
type RefundOrder struct{}

// Definition requires a recent identity check to close the order.
func (RefundOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Refund").Icon(schema.IconUndo2).Color(schema.ColorDanger).
		RequiresConfirmation().ModalDescription("The customer gets back what they paid.").
		RequiresPasswordConfirmation().
		VisibleFunc(func(o *models.Order) bool { return o.Status != models.OrderStatusCancelled })
}

// Authorize reserves refunds for admins.
func (RefundOrder) Authorize(_ context.Context, user *models.User, _ *models.Order) error {
	if user.Role != models.RoleAdmin {
		return auth.Deny("Only an admin refunds an order.")
	}
	return nil
}

// Handle records how much the customer received.
func (RefundOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{
		"status": models.OrderStatusCancelled,
		"notes":  "Refunded $" + order.Total.String() + ".",
	}); err != nil {
		return nil, err
	}
	return action.Success("Order #" + order.Number + " refunded."), nil
}

//#endregion actions/modals/confirmation-4

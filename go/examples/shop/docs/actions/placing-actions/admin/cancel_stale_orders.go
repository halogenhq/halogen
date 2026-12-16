package admin

//#region actions/placing-actions/2
import (
	"context"
	"fmt"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// CancelStaleOrders cancels the orders whose payment hasn't cleared in 30
// days.
type CancelStaleOrders struct{}

// Definition asks the admin to confirm what is cancelled.
func (CancelStaleOrders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Icon(schema.IconClock).
		RequiresConfirmation().
		ModalDescription("Pending orders placed more than 30 days ago are cancelled.")
}

// Authorize keeps the cleanup to admins.
func (CancelStaleOrders) Authorize(_ context.Context, user *models.User) error {
	if user.Role != models.RoleAdmin {
		return auth.Deny("Only an admin cancels orders in bulk.")
	}

	return nil
}

// Handle cancels every pending order older than the cutoff.
func (CancelStaleOrders) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	cutoff := date.Now(ctx).AddDate(0, 0, -30)
	count, err := model.Query[models.Order]().
		WhereEq("status", models.OrderStatusPending).
		WhereLt("placed_at", cutoff).
		Update(ctx, db.Values{"status": models.OrderStatusCancelled})
	if err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("Cancelled %d stale orders.", count)), nil
}

//#endregion actions/placing-actions/2

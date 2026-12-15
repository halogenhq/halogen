// Package admin holds the reports dashboard's header action, of the Go
// edition's page "Build a dashboard" (docs/go/widgets/dashboards.md).
package admin

//#region widgets/dashboards/7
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

// CancelUnpaidOrders cancels the orders still pending a week after they
// were placed.
type CancelUnpaidOrders struct{}

// Definition asks the user to confirm before anything is cancelled.
func (CancelUnpaidOrders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Cancel unpaid orders").
		Icon(schema.IconCircleX).
		RequiresConfirmation().
		ModalDescription("Orders still pending after 7 days are cancelled.")
}

// Authorize lets the admins cancel orders.
func (CancelUnpaidOrders) Authorize(_ context.Context, user *models.User) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

// Handle cancels each order pending for more than a week.
func (CancelUnpaidOrders) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	weekAgo := date.Now(ctx).AddDate(0, 0, -7)
	cancelled, err := model.Query[models.Order]().
		WhereEq("status", models.OrderStatusPending).
		WhereLt("placed_at", weekAgo).
		Update(ctx, db.Values{"status": models.OrderStatusCancelled})
	if err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("%d orders cancelled.", cancelled)), nil
}

//#endregion widgets/dashboards/7

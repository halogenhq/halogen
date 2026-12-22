package admin

//#region getting-started/tutorial-actions/2
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// MarkAsShipped hands a pending or processing order to the carrier, from its row.
type MarkAsShipped struct{}

// Definition shows the action with a truck.
func (MarkAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck).Optimistic(shipped)
}

// Authorize lets the team ship an open order.
func (MarkAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle ships order, with a toast that names it.
func (MarkAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := ship(ctx, order); err != nil {
		return nil, err
	}

	return action.Success("Order #" + order.Number + " shipped."), nil
}

func ship(ctx context.Context, order *models.Order) error {
	return model.Update(ctx, order, db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()})
}

func shipped(o *models.Order) *action.RowPatch {
	return action.NewRowPatch().Set(&o.Status, models.OrderStatusShipped)
}

//#endregion getting-started/tutorial-actions/2

//#region getting-started/tutorial-actions/4

// MarkSelectedAsShipped hands every selected order that is still open to the carrier, and skips the others.
type MarkSelectedAsShipped struct{}

// Definition clears the selection after shipping.
func (MarkSelectedAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Mark as shipped").
		Icon(schema.IconTruck).
		DeselectRecordsAfterCompletion().
		Optimistic(shipped)
}

// Authorize lets the team ship an open order.
func (MarkSelectedAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle ships order, one of the selected orders.
func (MarkSelectedAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) error {
	return ship(ctx, order)
}

//#endregion getting-started/tutorial-actions/4

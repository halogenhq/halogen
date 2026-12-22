package admin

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

// MarkSelectedAsShipped hands every selected order that is still open to the
// carrier, and skips the others. The selected rows show the orders shipped at
// once, while the server writes them.
type MarkSelectedAsShipped struct{}

// Definition labels the action as the row's, and clears the selection once
// it has run.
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

func ship(ctx context.Context, order *models.Order) error {
	return model.Update(ctx, order, db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()})
}

func shipped(order *models.Order) *action.RowPatch {
	return action.NewRowPatch().Set(&order.Status, models.OrderStatusShipped)
}

// MarkAsShipped hands a pending or processing order to the carrier. The row
// shows it shipped at once, while the server writes it.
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

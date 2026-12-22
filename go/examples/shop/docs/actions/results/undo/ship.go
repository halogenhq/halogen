// Package admin holds the action samples for docs/actions/results-and-undo.md.
package admin

//#region actions/results/undo-1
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

// MarkSelectedAsShipped marks each open order in the selection as shipped.
type MarkSelectedAsShipped struct{}

// Definition updates the rows immediately and offers Undo after the run.
func (MarkSelectedAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Mark as shipped").Icon(schema.IconTruck).
		DeselectRecordsAfterCompletion().
		Optimistic(func(o *models.Order) *action.RowPatch {
			return action.NewRowPatch().Set(&o.Status, models.OrderStatusShipped)
		}).
		Undoable()
}

// Authorize checks each order before shipping it.
func (MarkSelectedAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle records when the order left the warehouse.
func (MarkSelectedAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) error {
	return model.Update(ctx, order, db.Values{
		"status":     models.OrderStatusShipped,
		"shipped_at": date.Now(ctx).UTC(),
	})
}

//#endregion actions/results/undo-1

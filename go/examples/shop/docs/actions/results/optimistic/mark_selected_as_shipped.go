package admin

//#region actions/results/optimistic-2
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

// MarkSelectedAsShipped hands every selected order that is still open to
// the carrier, and shows them as shipped while the run writes them.
type MarkSelectedAsShipped struct{}

func (MarkSelectedAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Mark as shipped").
		Icon(schema.IconTruck).
		DeselectRecordsAfterCompletion().
		Optimistic(func(o *models.Order) *action.RowPatch {
			return action.NewRowPatch().Set(&o.Status, models.OrderStatusShipped)
		})
}

func (MarkSelectedAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

func (MarkSelectedAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) error {
	return model.Update(ctx, order, db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()})
}

//#endregion actions/results/optimistic-2

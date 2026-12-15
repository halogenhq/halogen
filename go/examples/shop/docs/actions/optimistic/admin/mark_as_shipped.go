// Package admin holds the actions of the Go edition's page "Show the
// outcome at once" (docs/go/actions/optimistic.md).
package admin

//#region actions/optimistic/1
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

// MarkAsShipped hands an open order to the carrier, and shows it as shipped
// in its row while the request runs.
type MarkAsShipped struct{}

func (MarkAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck).Optimistic(func(o *models.Order) *action.RowPatch {
		return action.NewRowPatch().Set(&o.Status, models.OrderStatusShipped)
	})
}

func (MarkAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

func (MarkAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	shipped := db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()}
	if err := model.Update(ctx, order, shipped); err != nil {
		return nil, err
	}

	return action.Success("Order #" + order.Number + " shipped."), nil
}

//#endregion actions/optimistic/1

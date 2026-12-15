// Package admin holds the shipping action with its key binding, of the Go
// edition's page "Bind keys to actions" (docs/go/actions/key-bindings.md).
package admin

//#region actions/key-bindings/1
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

// MarkAsShipped hands an open order to the carrier, from its row or with S
// on the focused row.
type MarkAsShipped struct{}

// Definition shows the action with a truck, and binds it to S.
func (MarkAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck).KeyBindings(action.NewKeyBinding(action.KeyS))
}

// Authorize lets the team ship an open order.
func (MarkAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle ships order now.
func (MarkAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	shipped := db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()}
	if err := model.Update(ctx, order, shipped); err != nil {
		return nil, err
	}

	return action.Success("Order #" + order.Number + " shipped."), nil
}

//#endregion actions/key-bindings/1

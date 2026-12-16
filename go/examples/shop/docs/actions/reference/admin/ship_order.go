// Package admin holds the action of the Go edition's page "Action
// definitions and results" (docs/go/actions/reference.md).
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

//#region actions/reference/1

// ShipOrder hands an open order to the carrier, under the ID mark-as-shipped
// in place of the ship-order that its type's name gives.
type ShipOrder struct{}

// Definition names the action.
func (ShipOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Name("mark-as-shipped").Icon(schema.IconTruck)
}

//#endregion actions/reference/1

// Authorize lets the team ship an open order.
func (ShipOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle ships the order.
func (ShipOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()}); err != nil {
		return nil, err
	}

	return action.Success("Order #" + order.Number + " shipped."), nil
}

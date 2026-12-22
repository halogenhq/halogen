package admin

//#region actions/index/call-a-service
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"

	"shop/models"
	"shop/policies"
)

// BookPickup asks the carrier to collect an order.
type BookPickup struct{}

// Definition keeps the carrier's call out of a database transaction.
func (BookPickup) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.WithoutDatabaseTransactions()
}

// Authorize lets the team book a pickup for an open order.
func (BookPickup) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle writes the carrier's reference on the order.
func (BookPickup) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	// The carrier may take seconds to answer.
	reference, err := bookPickup(ctx, order)
	if err != nil {
		return nil, err
	}
	if err := model.Update(ctx, order, db.Values{
		"status": models.OrderStatusProcessing,
		"notes":  "Pickup " + reference,
	}); err != nil {
		return nil, err
	}

	return action.Success("Pickup booked."), nil
}

//#endregion actions/index/call-a-service

func bookPickup(context.Context, *models.Order) (string, error) { return "PU-1", nil }

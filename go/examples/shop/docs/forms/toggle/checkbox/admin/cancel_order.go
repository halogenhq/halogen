package admin

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
	"shop/policies"
)

// CancelOrder cancels a refunded order before shipment.
type CancelOrder struct{}

// Refund records the staff member's confirmations.
type Refund struct {
	Refunded   bool `json:"refunded"`
	Dispatched bool `json:"dispatched"`
}

// Definition asks whether the money is back and the parcel still here.
func (CancelOrder) Definition(d *action.Definition[models.Order, Refund]) *action.Definition[models.Order, Refund] {
	return d.Schema(func(in *Refund) []form.Component {
		return []form.Component{
			//#region forms/toggle/checkbox-4
			form.NewCheckbox(&in.Refunded).
				Label("The customer's payment is refunded").
				Accepted(),
			//#endregion forms/toggle/checkbox-4
			//#region forms/toggle/checkbox-declined
			form.NewCheckbox(&in.Dispatched).
				Label("The parcel has left the warehouse").
				Declined(),
			//#endregion forms/toggle/checkbox-declined
		}
	})
}

// Authorize restricts cancellations to open orders.
func (CancelOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	if err := policies.UpdateOrder(order)(ctx, user); err != nil {
		return err
	}
	return auth.Allow(order.Status.IsOpen())
}

// Handle cancels the order.
func (CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ Refund) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled}); err != nil {
		return nil, err
	}
	return action.Success("Order #" + order.Number + " cancelled."), nil
}

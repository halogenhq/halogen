package admin

//#region forms/expressions/live-fields-4
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ShipInput is the carrier that takes an order and its tracking number.
type ShipInput struct {
	Carrier        string `json:"carrier"`
	TrackingNumber string `json:"tracking_number"`
}

// ShipWithCarrier hands an open order to a carrier.
type ShipWithCarrier struct{}

// Definition asks for the carrier and the tracking number.
func (ShipWithCarrier) Definition(d *action.Definition[models.Order, ShipInput]) *action.Definition[models.Order, ShipInput] {
	return d.Icon(schema.IconTruck).
		Schema(func(in *ShipInput) []form.Component {
			return []form.Component{
				form.NewSelect(&in.Carrier).
					Options(form.Option("ups", "UPS"), form.Option("fedex", "FedEx"), form.Option("dhl", "DHL")).
					Required().
					AfterStateUpdated(func(_ context.Context, state *form.State) error {
						// UPS numbers start with 1Z, which the team completes from the label.
						if carrier, ok := state.Get(&in.Carrier); ok && carrier == "ups" {
							state.Set(&in.TrackingNumber, "1Z")
						}

						return nil
					}),
				form.NewTextInput(&in.TrackingNumber).Required().MaxLength(40),
			}
		})
}

// Authorize lets the team ship an open order.
func (ShipWithCarrier) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle marks the order shipped.
func (ShipWithCarrier) Handle(ctx context.Context, order *models.Order, _ *models.User, _ ShipInput) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()}); err != nil {
		return nil, err
	}

	return action.Success("Order #" + order.Number + " shipped."), nil
}

//#endregion forms/expressions/live-fields-4

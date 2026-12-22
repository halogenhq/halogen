// Package admin holds the action samples for docs/actions/results-and-undo.md.
package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	shop "shop/admin"
	"shop/models"
)

// CheckParcel tells where an order's parcel is.
type CheckParcel struct{ shop.MarkAsShipped }

//#region actions/results-and-undo/outcomes

// Handle says what stands between the order and its customer.
func (CheckParcel) Handle(_ context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	switch order.Status {
	case models.OrderStatusPending:
		return action.Danger("The payment hasn't cleared yet."), nil
	case models.OrderStatusShipped:
		return action.Notify(halogen.NewNotification("The parcel is already on its way.").
			Status(schema.StatusInfo)), nil
	}

	return action.None(), nil
}

//#endregion actions/results-and-undo/outcomes

//#region actions/results-and-undo/redirects

// OpenOrder opens the page of order in orders, the panel's orders resource.
func OpenOrder(ctx context.Context, orders *halogen.Resource[models.Order, models.User], order *models.Order) (*action.Result, error) {
	edit, err := orders.EditURL(ctx, order)
	if err != nil {
		return nil, err
	}

	return action.Success("Order placed.").Redirect(edit), nil
}

// OpenCarrier opens the carrier's site in a tab of its own.
func OpenCarrier(order *models.Order) *action.Result {
	return action.Success("Pickup booked.").
		RedirectExternal("https://carrier.example/track/" + order.Number).
		OpenInNewTab()
}

//#endregion actions/results-and-undo/redirects

//#region actions/results-and-undo/data

// Pickup is what the carrier answered.
type Pickup struct {
	Reference string `json:"reference"`
}

// Booked carries the pickup's reference beside the toast.
func Booked(reference string) *action.Result {
	return action.Success("Pickup booked.").Data(Pickup{Reference: reference})
}

//#endregion actions/results-and-undo/data

//#region actions/results-and-undo/changes

// MoveTo moves product to shelf and reports where it stood.
func MoveTo(ctx context.Context, product *models.Product, shelf string) (*action.Result, error) {
	before, err := moveStock(ctx, product, shelf)
	if err != nil {
		return nil, err
	}
	if err := action.Changed(ctx, action.NewChange("shelf", "Shelf", before, shelf)); err != nil {
		return nil, err
	}

	return action.Success("Product moved."), nil
}

//#endregion actions/results-and-undo/changes

func moveStock(context.Context, *models.Product, string) (string, error) { return "A-1", nil }

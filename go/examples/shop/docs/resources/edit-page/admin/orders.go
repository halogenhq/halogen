package admin

import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

//#region resources/edit-page/5

// Orders is the customers' orders, whose edit page offers to cancel the
// order or delete it.
func Orders() *halogen.Resource[models.Order, models.User] {
	return halogen.NewResource[models.Order, models.User]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		}).
		EditHeaderActions(action.NewRecordAction(CancelOrder{}), action.NewDeleteAction())
}

// CancelOrder cancels an order that hasn't shipped.
type CancelOrder struct{}

// Definition shows the action with a crossed circle, and asks the user to
// confirm.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconCircleX).RequiresConfirmation()
}

// Authorize allows the action on an open order alone.
func (CancelOrder) Authorize(_ context.Context, _ *models.User, order *models.Order) error {
	if order.Status.IsOpen() {
		return nil
	}

	return auth.Deny("Only a pending or processing order is cancelled.")
}

// Handle cancels order.
func (CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled}); err != nil {
		return nil, err
	}

	return action.Success("Order #" + order.Number + " cancelled."), nil
}

//#endregion resources/edit-page/5

//#region resources/edit-page/6

// LockedOrders is the customers' orders, whose edit page locks an order
// once it is delivered or cancelled.
func LockedOrders() *halogen.Resource[models.Order, models.User] {
	return halogen.NewResource[models.Order, models.User]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.ShippingCountry).Required().MaxLength(100),
				form.NewTextarea(&o.Notes).Rows(3),
			)
		}).
		FormLockedFunc(func(_ context.Context, order *models.Order) (string, error) {
			switch order.Status {
			case models.OrderStatusDelivered:
				return "This order was delivered, so it can't change.", nil
			case models.OrderStatusCancelled:
				return "This order was cancelled, so it can't change.", nil
			}
			return "", nil
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion resources/edit-page/6

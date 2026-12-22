// Package admin holds the action samples for docs/actions/bulk-actions.md.
package admin

import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	shop "shop/admin"
	"shop/models"
)

// OrderTable offers the checkboxes without a bulk action.
func OrderTable(o *models.Order) *table.Table {
	//#region actions/bulk-actions/selectable
	return table.New(table.NewTextColumn(&o.Number)).
		Selectable().
		Paginated(10, 25, 50).
		MaxSelectableRecords(50)
	//#endregion actions/bulk-actions/selectable
}

// RefundSelected closes the selected orders.
type RefundSelected struct{ shop.MarkSelectedAsShipped }

//#region actions/bulk-actions/skip

// Handle skips an unpaid order and fails one that cost nothing.
func (RefundSelected) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) error {
	if order.Status == models.OrderStatusPending {
		return action.Skip("waiting for payment")
	}
	if order.Total.IsZero() {
		return action.Fail("nothing to refund")
	}

	return model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled})
}

//#endregion actions/bulk-actions/skip

// MarkSelectedAsShipped hands the selected orders to the carrier.
type MarkSelectedAsShipped struct{ shop.MarkSelectedAsShipped }

//#region actions/bulk-actions/titles

// Definition heads the toast with the shop's own words.
func (MarkSelectedAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck).
		SuccessNotificationTitle("The carrier has every order").
		FailureNotificationTitle("Some orders stayed behind")
}

//#endregion actions/bulk-actions/titles

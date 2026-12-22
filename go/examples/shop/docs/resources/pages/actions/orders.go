// Package admin holds the header action of the page "Resource pages"
// (docs/resources/listing-records.md).
package admin

//#region resources/pages/1
import (
	"context"
	"fmt"

	"go.laravel.com/auth"
	"go.laravel.com/date"
	"go.laravel.com/db"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lists the orders, and lets an admin cancel the unpaid ones from
// the list's header.
func Orders() *Resource[models.Order] {
	orders := panels.NewResource[models.Order]()
	return orders.
		Policy(Policy[models.Order]{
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
		IndexHeaderActions(action.NewResourceAction(CancelUnpaidOrders{orders}))
}

// CancelUnpaidOrders cancels the orders whose payment hasn't cleared in two
// weeks.
type CancelUnpaidOrders struct{ orders *Resource[models.Order] }

// Definition asks for a confirmation before it cancels anything.
func (CancelUnpaidOrders) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Cancel unpaid orders").
		Icon(schema.IconCircleX).
		RequiresConfirmation()
}

// Authorize lets an admin alone cancel the orders.
func (CancelUnpaidOrders) Authorize(_ context.Context, user *models.User) error {
	if user.Role == models.RoleAdmin {
		return nil
	}

	return auth.Deny("Only an admin cancels unpaid orders.")
}

// Handle cancels the pending orders placed more than 14 days ago.
func (a CancelUnpaidOrders) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	cutoff := date.Now(ctx).AddDate(0, 0, -14)
	orders, err := a.orders.ScopedQuery(ctx)
	if err != nil {
		return nil, err
	}
	cancelled, err := orders.
		WhereEq("status", models.OrderStatusPending).
		WhereLt("placed_at", cutoff).
		Update(ctx, db.Values{"status": models.OrderStatusCancelled})
	if err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("Cancelled %d unpaid orders.", cancelled)), nil
}

//#endregion resources/pages/1

//#region resources/listing-records/transfers

func transfers(orders *Resource[models.Order]) {
	orders.IndexHeaderActions(action.NewImportAction(), action.NewExportAction())
}

//#endregion resources/listing-records/transfers

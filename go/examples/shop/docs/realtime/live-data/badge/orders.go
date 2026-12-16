// Package admin holds the orders resource with the count of its pending
// orders of the Go edition's page "Keep lists, records and widgets live"
// (docs/go/realtime/live-data.md).
package admin

//#region realtime/live-data/7
import (
	"context"
	"strconv"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders counts the pending orders that the user reaches beside the list's
// item.
func Orders() *halogen.Resource[models.Order, models.User] {
	orders := panels.NewResource[models.Order]()

	return orders.
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		NavigationBadgeFunc(func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
			scoped, err := orders.ScopedQuery(ctx)
			if err != nil {
				return nil, err
			}
			pending, err := scoped.WhereEq("status", models.OrderStatusPending).Count(ctx)
			if err != nil || pending == 0 {
				return nil, err
			}
			return &schema.NavigationBadge{Label: strconv.Itoa(pending), Color: schema.ColorWarning}, nil
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number))
		})
}

//#endregion realtime/live-data/7

var panels = halogen.For[models.User]()

// Package admin holds the late orders' tab of the page "Add tabs to a list"
// (docs/tables/tabs-and-saved-views.md).
package admin

//#region tables/saved-views/tabs-3
import (
	"context"
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lists the orders, with a tab of the late ones.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required())
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number)).Tabs(
				table.NewTab("all"),
				table.NewTab("late").
					Icon(schema.IconAlarmClock).
					Constraint(&o.ShippedAt, table.IsNull()).
					QueryFunc(late).
					BadgeCount().
					BadgeColor(schema.ColorDanger),
			)
		})
}

// late keeps the open orders placed more than three days ago, which the team
// ships first.
func late(_ context.Context, query *model.Builder[models.Order], _ *models.User) *model.Builder[models.Order] {
	return query.
		WhereIn("status", []models.OrderStatus{models.OrderStatusPending, models.OrderStatusProcessing}).
		WhereLt("placed_at", time.Now().Add(-72*time.Hour))
}

//#endregion tables/saved-views/tabs-3

var panels = halogen.For[models.User]()

// Package admin holds the samples of the page "Add tabs to a list"
// (docs/tables/tabs-and-saved-views.md).
package admin

//#region tables/saved-views/tabs-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lists the orders under a tab for each queue, counting the pending
// and processing ones.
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
				table.NewTab("pending").
					Icon(schema.IconClock).
					Filter(&o.Status, models.OrderStatusPending).
					BadgeCount().
					BadgeColor(schema.ColorWarning),
				table.NewTab("processing").
					Icon(schema.IconPackage).
					Filter(&o.Status, models.OrderStatusProcessing).
					BadgeCount().
					BadgeColor(schema.ColorInfo),
				table.NewTab("shipped").
					Icon(schema.IconTruck).
					Filter(&o.Status, models.OrderStatusShipped),
			)
		})
}

//#endregion tables/saved-views/tabs-1

//#region tables/saved-views/tabs-2

// ToShipTab keeps the orders that still wait to leave the warehouse.
func ToShipTab(o *models.Order) *table.Tab {
	return table.NewTab("to_ship").
		Label("To ship").
		Constraint(&o.Status, table.IsOneOf(models.OrderStatusPending, models.OrderStatusProcessing)).
		Constraint(&o.ShippedAt, table.IsNull()).
		BadgeCount()
}

//#endregion tables/saved-views/tabs-2

//#region tables/saved-views/tabs-4

// AllFirstTable opens on all the orders, with the pending ones a tab away.
func AllFirstTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Status),
	).
		Tabs(
			table.NewTab("pending").Filter(&o.Status, models.OrderStatusPending),
			table.NewTab("all"),
		).
		DefaultTab("all")
}

//#endregion tables/saved-views/tabs-4

var panels = halogen.For[models.User]()

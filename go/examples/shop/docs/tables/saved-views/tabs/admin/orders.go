// Package admin holds the samples of the page "Tabs & Saved Views"
// (docs/tables/tabs-and-saved-views.md).
package admin

//#region tables/saved-views/tabs-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lists the orders under a tab for each queue.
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
			return table.New(table.NewTextColumn(&o.Number).Searchable()).Tabs(
				table.NewTab("all"),
				table.NewTab("pending").Filter(&o.Status, models.OrderStatusPending),
				table.NewTab("shipped").Filter(&o.Status, models.OrderStatusShipped),
			)
		})
}

//#endregion tables/saved-views/tabs-1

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

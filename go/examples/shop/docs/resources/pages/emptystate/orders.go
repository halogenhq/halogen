// Package admin holds the empty list of the page "Resource pages"
// (docs/resources/listing-records.md).
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders tells a store that awaits its first sale when its orders show.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required())
		}).
		Table(OrdersTable)
}

// OrdersTable lists the orders' numbers, and explains an empty list.
func OrdersTable(o *models.Order) *table.Table {
	list := table.New(table.NewTextColumn(&o.Number))
	//#region resources/pages/4
	list.EmptyStateHeading("No orders yet").
		EmptyStateDescription("Orders show here once a customer checks out.").
		EmptyStateIcon(schema.IconShoppingCart)
	//#endregion resources/pages/4

	return list
}

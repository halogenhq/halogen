// Package admin holds the list's tabs of the Go edition's page "Customize
// the List page" (docs/go/resources/list-page.md).
package admin

//#region resources/list-page/3
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders splits the list into all the orders, the pending ones and the
// shipped ones.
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
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable()).Tabs(
				table.NewTab("all"),
				table.NewTab("pending").
					Icon(schema.IconClock).
					Filter(&o.Status, models.OrderStatusPending),
				table.NewTab("shipped").
					Icon(schema.IconTruck).
					Filter(&o.Status, models.OrderStatusShipped),
			)
		})
}

//#endregion resources/list-page/3

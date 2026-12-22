// Package admin holds the summary above the list of the page "Resource pages"
// (docs/resources/listing-records.md).
package admin

//#region resources/pages/2
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
	"shop/policies"
)

// Orders shows the month's orders by status between the list's heading and
// its records.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		HeaderWidgets(halogenwidgets.New(widgets.OrdersByStatus{}).On(halogenwidgets.PageIndex)).
		FooterWidgets(halogenwidgets.New(widgets.RevenuePerWeek{}).On(halogenwidgets.PageIndex)).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion resources/pages/2

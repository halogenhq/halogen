// Package admin holds the list's width of the Go edition's page "Customize
// the List page" (docs/go/resources/list-page.md).
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders gives the list the whole width of the window.
func Orders() *Resource[models.Order] {
	//#region resources/list-page/5
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		MaxContentWidth(schema.WidthFull).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		//#endregion resources/list-page/5
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required())
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number))
		})
}

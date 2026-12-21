// Package admin holds the samples of the page "Lifecycle hooks and writes"
// (docs/resources/lifecycle-hooks.md).
package admin

//#region resources/lifecycle-hooks/stale-saves-2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders versions each order by its save counter, so that a save from an
// order that another save changed since writes nothing.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Version(func(o *models.Order) *int64 { return &o.LockVersion }).
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20),
				form.NewTextarea(&o.Notes).Rows(3),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion resources/lifecycle-hooks/stale-saves-2

var panels = halogen.For[models.User]()

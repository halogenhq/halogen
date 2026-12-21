// Package admin holds the orders whose timeline restores an earlier value, of
// the page "Keep an activity log" (docs/go/resources/activity-log.md).
package admin

//#region resources/activity-log/restorable
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lets whoever may update an order put back what an entry of its
// timeline changed, at the order's version.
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
		Restorable().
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

//#endregion resources/activity-log/restorable

var panels = halogen.For[models.User]()

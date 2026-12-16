// Package admin holds the orders list that refreshes at once of the Go
// edition's page "Keep lists, records and widgets live"
// (docs/go/realtime/live-data.md).
package admin

//#region realtime/live-data/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the list that the team ships the orders from.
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
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Prefix("#").Searchable(),
				table.NewTextColumn(&o.Status).Badge(),
			).
				// The team ships from this list together, and each sees the others' work go.
				AutoRefresh()
		})
}

//#endregion realtime/live-data/1

var panels = halogen.For[models.User]()

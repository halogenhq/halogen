package admin

//#region tables/filters/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders narrows the list by status and by the day placed.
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
			return table.New(table.NewTextColumn(&o.Number)).Filters(
				table.NewSelectFilter(&o.Status).EnumOptions(models.OrderStatuses...),
				table.NewDateFilter(&o.PlacedAt).Label("Placed"),
			)
		})
}

//#endregion tables/filters/1

var panels = halogen.For[models.User]()

package admin

//#region infolists/icon-entry/8
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders shows an icon for an order's status.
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
			return form.New(
				form.NewTextInput(&o.Number).Required(),
			)
		}).
		Infolist(func(o *models.Order) *entries.Infolist {
			return entries.New(
				entries.NewIconEntry(&o.Status).
					EnumIcons(models.OrderStatuses...).
					EnumColors(models.OrderStatuses...).
					EnumLabels(models.OrderStatuses...),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
			)
		})
}

//#endregion infolists/icon-entry/8

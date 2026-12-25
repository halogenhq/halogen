package admin

//#region tables/icon-column/3
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders shows an icon for each status.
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
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewIconColumn(&o.Status).Icons(
					table.ValueIcon(models.OrderStatusPending, schema.IconClock),
					table.ValueIcon(models.OrderStatusShipped, schema.IconTruck),
					table.ValueIcon(models.OrderStatusProcessing, schema.IconPackage),
				),
			)
		})
}

//#endregion tables/icon-column/3

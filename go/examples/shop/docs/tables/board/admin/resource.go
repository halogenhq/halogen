package admin

//#region tables/board/1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders moves orders between the columns of a board.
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
				form.NewSelect(&o.Status).EnumOptions(models.OrderStatuses...).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).CardTitle(),
				table.NewTextColumn(&o.ShippingCountry).CardBadge(),
				table.NewTextColumn(&o.Total).Money("USD").CardMeta(),
			).Board(table.NewBoard(&o.Status).Columns(models.OrderStatuses...))
		})
}

//#endregion tables/board/1

var panels = halogen.For[models.User]()

package admin

//#region tables/filters/query-builder-1
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lets the team write its own rules.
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
				table.NewTextColumn(&o.Number),
			).Filters(
				table.NewQueryBuilder().Label("Rules").Constraints(
					table.NewTextConstraint(&o.ShippingCountry).Label("Ships to"),
					table.NewSelectConstraint(&o.Status).EnumOptions(models.OrderStatuses...),
					table.NewDateConstraint(&o.PlacedAt).Label("Placed"),
				),
			)
		})
}

//#endregion tables/filters/query-builder-1

var panels = halogen.For[models.User]()

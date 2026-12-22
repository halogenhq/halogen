package admin

//#region resources/global-search/2
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, which the command palette finds by their
// number or by their customer's name.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		GloballySearchableAttributes(func(o *models.Order) []any {
			return []any{
				&o.Number,
				halogen.GlobalSearchRelationship(&o.Customer, func(c *models.Customer) *string { return &c.Name }),
			}
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable()).
				Filters(table.NewRelationshipSelectFilter(&o.Customer, "name"))
		})
}

//#endregion resources/global-search/2

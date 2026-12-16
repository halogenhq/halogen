package admin

//#region resources/global-search/7
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, whose group shows five matches, after
// the groups that keep the default order.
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
		GlobalSearchResultsLimit(5).
		GlobalSearchSort(1).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

//#endregion resources/global-search/7

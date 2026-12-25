package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, whose results name the customer and the
// total.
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
		//#region resources/global-search/4
		ModifyGlobalSearchQueryFunc(func(_ context.Context, query *model.Builder[models.Order], _ string) (*model.Builder[models.Order], error) {
			return query.With("customer"), nil
		}).
		GlobalSearchResultDetailsFunc(func(_ context.Context, o *models.Order) []halogen.GlobalSearchDetail {
			return []halogen.GlobalSearchDetail{
				{Label: "Customer", Value: o.Customer.Name},
				{Label: "Total", Value: "$" + o.Total.String()},
			}
		}).
		//#endregion resources/global-search/4
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

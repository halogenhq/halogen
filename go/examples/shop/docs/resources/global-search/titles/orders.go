package admin

import (
	"context"
	"net/url"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, whose results open the list searched by
// the order's number, beside the row's actions.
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
		//#region resources/global-search/5
		GlobalSearchResultTitleFunc(func(_ context.Context, o *models.Order) string {
			return "Order #" + o.Number
		}).
		GlobalSearchResultURLFunc(func(_ context.Context, o *models.Order) (string, error) {
			return "/admin/orders?search=" + url.QueryEscape(o.Number), nil
		}).
		//#endregion resources/global-search/5
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

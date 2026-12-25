package admin

//#region resources/global-search/12
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// OrderItems is the lines of an order, which the palette finds by their
// product's name and titles with it.
func OrderItems(orders *Resource[models.Order]) *Resource[models.OrderItem] {
	return panels.NewResource[models.OrderItem]().
		ParentResource(orders, func(i *models.OrderItem) **models.Order { return &i.Order }).
		NavigationLabel("Items").
		Policy(Policy[models.OrderItem]{
			ViewAny: policies.ViewAnyOrderItems,
			Create:  policies.CreateOrderItem,
			Update:  policies.UpdateOrderItem,
			Delete:  policies.DeleteOrderItem,
		}).
		GloballySearchableAttributes(func(i *models.OrderItem) []any {
			return []any{
				halogen.GlobalSearchRelationship(&i.Product, func(p *models.Product) *string { return &p.Name }),
			}
		}).
		ModifyGlobalSearchQueryFunc(func(_ context.Context, query *model.Builder[models.OrderItem], _ string) (*model.Builder[models.OrderItem], error) {
			return query.With("product"), nil
		}).
		GlobalSearchResultTitleFunc(func(_ context.Context, i *models.OrderItem) string { return i.Product.Name }).
		GlobalSearchResultDetailsFunc(func(_ context.Context, i *models.OrderItem) []halogen.GlobalSearchDetail {
			return []halogen.GlobalSearchDetail{{Label: "Order", Value: "#" + i.Order.Number}}
		}).
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(form.NewTextInput(&i.Quantity).Required().MinValue(1))
		}).
		Table(func(i *models.OrderItem) *table.Table {
			return table.New(table.NewRelationshipTextColumn(&i.Product, "name").Label("Product"))
		})
}

//#endregion resources/global-search/12

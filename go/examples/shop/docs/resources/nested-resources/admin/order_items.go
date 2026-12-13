// Package admin holds the orders' lines of the Go edition's page "Nest a
// resource under its parent" (docs/go/resources/nested-resources.md).
package admin

//#region resources/nested-resources/1
import (
	"context"
	"strconv"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the orders, whose pages are the order, its editing and its
// lines.
func Orders() *halogen.Resource[models.Order, models.User] {
	return halogen.NewResource[models.Order, models.User]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Infolist(func(o *models.Order) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&o.Number).Prefix("#"))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// OrderItems is the lines of an order, under the order's URL and
// breadcrumbs.
func OrderItems(orders *halogen.Resource[models.Order, models.User]) *halogen.Resource[models.OrderItem, models.User] {
	return halogen.NewResource[models.OrderItem, models.User]().
		ParentResource(orders, func(i *models.OrderItem) **models.Order { return &i.Order }).
		NavigationLabel("Items").
		ParentNavigationBadgeFunc(func(ctx context.Context, _ *models.User, order *models.Order) (*schema.NavigationBadge, error) {
			lines, err := model.Related[models.OrderItem](order, "items").Count(ctx)
			if err != nil || lines == 0 {
				return nil, err
			}
			return &schema.NavigationBadge{Label: strconv.Itoa(lines)}, nil
		}).
		Policy(halogen.Policy[models.OrderItem, models.User]{
			ViewAny: policies.ViewAnyOrderItems,
			Create:  policies.CreateOrderItem,
			Update:  policies.UpdateOrderItem,
			Delete:  policies.DeleteOrderItem,
		}).
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(
				form.NewSelect(&i.ProductID).
					Relationship(&i.Product, "name").
					Label("Product").
					Searchable().
					Required(),
				form.NewTextInput(&i.Quantity).Required().MinValue(1),
				form.NewTextInput(&i.UnitPrice).Prefix("$").Required().MinValue(0),
			)
		}).
		Table(func(i *models.OrderItem) *table.Table {
			return table.New(
				table.NewRelationshipTextColumn(&i.Product, "name").Label("Product"),
				table.NewTextColumn(&i.Quantity).Numeric(0),
				table.NewTextColumn(&i.UnitPrice).Label("Each").Money("USD"),
			)
		})
}

// OrdersWithItems returns the orders and their lines, which the panel
// registers together, with the lines on each order's sub-navigation.
func OrdersWithItems() (*halogen.Resource[models.Order, models.User], *halogen.Resource[models.OrderItem, models.User]) {
	orders := Orders()
	items := OrderItems(orders)
	orders.RecordSubNavigation(halogen.NewSubNavigation[models.Order, models.User]().View().Edit().Resource(items))

	return orders, items
}

//#endregion resources/nested-resources/1

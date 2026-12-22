// Package admin holds the orders' lines of the page "Relation managers"
// (docs/resources/managing-relationships.md).
package admin

//#region resources/relation-managers/nested-resources-1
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
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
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
func OrderItems(orders *Resource[models.Order]) *Resource[models.OrderItem] {
	return panels.NewResource[models.OrderItem]().
		ParentResource(orders, func(i *models.OrderItem) **models.Order { return &i.Order }).
		NavigationLabel("Items").
		ParentNavigationBadgeFunc(func(ctx context.Context, _ *models.User, order *models.Order) (*schema.NavigationBadge, error) {
			lines, err := model.Related[models.OrderItem](order).Count(ctx)
			if err != nil || lines == 0 {
				return nil, err
			}
			return &schema.NavigationBadge{Label: strconv.Itoa(lines)}, nil
		}).
		Policy(Policy[models.OrderItem]{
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
func OrdersWithItems() (*Resource[models.Order], *Resource[models.OrderItem]) {
	orders := Orders()
	items := OrderItems(orders)
	orders.RecordSubNavigation(panels.NewSubNavigation[models.Order]().View().Edit().Resource(items))

	return orders, items
}

//#endregion resources/relation-managers/nested-resources-1

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)

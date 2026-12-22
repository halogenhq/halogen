// Package admin holds the orders' lines of the page "Nested Resources"
// (docs/resources/nested-resources.md).
package admin

import (
	"context"
	"strconv"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

//#region resources/relation-managers/nested-resources-1

// OrderItems lists the lines of an order.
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

//#endregion resources/relation-managers/nested-resources-1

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
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// OrdersWithItems returns the orders and their lines, which the panel
// registers together, with the lines on each order's sub-navigation.
func OrdersWithItems() (*Resource[models.Order], *Resource[models.OrderItem]) {
	orders := Orders()
	items := OrderItems(orders)
	//#region resources/nested-resources/sub-navigation
	orders.RecordSubNavigation(
		panels.NewSubNavigation[models.Order]().View().Edit().Resource(items),
	)
	//#endregion resources/nested-resources/sub-navigation
	//#region resources/nested-resources/badge
	items.ParentNavigationBadgeFunc(func(ctx context.Context, _ *models.User, order *models.Order) (*schema.NavigationBadge, error) {
		lines, err := model.Related[models.OrderItem](order).Count(ctx)
		if err != nil || lines == 0 {
			return nil, err
		}

		return &schema.NavigationBadge{Label: strconv.Itoa(lines)}, nil
	})
	//#endregion resources/nested-resources/badge

	return orders, items
}

//#region resources/nested-resources/url

// ItemsURL returns the URL of the list of an order's items.
func ItemsURL(ctx context.Context, items *Resource[models.OrderItem], order *models.Order) (string, error) {
	return items.Under(order).IndexURL(ctx)
}

//#endregion resources/nested-resources/url

var panels = halogen.For[models.User]()

type (
	Resource[M any] = halogen.Resource[M, models.User]
	Policy[M any]   = halogen.Policy[M, models.User]
)

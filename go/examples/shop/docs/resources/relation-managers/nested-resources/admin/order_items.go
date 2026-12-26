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

// Package admin holds the tabs and the hooks of the customers' orders manager of
// the page "Managing Relationships" (docs/resources/managing-relationships.md).
package admin

import (
	"context"
	"strconv"

	"go.laravel.com/auth"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrdersManager lists a customer's orders, counted on its tab.
func OrdersManager() *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.Order { return &c.Orders }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		//#region resources/managing-relationships/title
		Title("Purchases").
		Icon(schema.IconShoppingBag).
		//#endregion resources/managing-relationships/title
		//#region resources/relation-managers/8
		BadgeFunc(func(ctx context.Context, c *models.Customer) (*schema.NavigationBadge, error) {
			orders, err := model.Query[models.Order]().WhereEq("customer_id", c.ID).Count(ctx)
			if err != nil || orders == 0 {
				return nil, err
			}

			return &schema.NavigationBadge{Label: strconv.Itoa(orders)}, nil
		}).
		//#endregion resources/relation-managers/8
		//#region resources/managing-relationships/visible
		VisibleFunc(func(c *models.Customer) bool { return c.DeletedAt == nil }).
		//#endregion resources/managing-relationships/visible
		//#region resources/managing-relationships/rules
		RulesFunc(func(o *models.Order) *string { return &o.Number },
			func(context.Context, *models.Order) ([]validation.Rule, error) {
				return []validation.Rule{rule.NotIn("TEST")}, nil
			}).
		//#endregion resources/managing-relationships/rules
		//#region resources/managing-relationships/locked
		FormLockedFunc(func(_ context.Context, o *models.Order) (string, error) {
			if o.Status == models.OrderStatusDelivered {
				return "This order was delivered, so it can't change.", nil
			}

			return "", nil
		}).
		//#endregion resources/managing-relationships/locked
		//#region resources/managing-relationships/hooks
		MutateBeforeCreate(func(ctx context.Context, data *form.FormData[models.Order]) error {
			data.Set(&data.Record().UserID, &auth.User[models.User](ctx).ID)

			return nil
		}).
		CreatedNotificationFunc(func(_ context.Context, o *models.Order) (*halogen.Notification, error) {
			return halogen.NewNotification("Order " + o.Number + " added").Status(schema.StatusSuccess), nil
		}).
		//#endregion resources/managing-relationships/hooks
		Form(func(o *models.Order) *form.Form { return form.New(form.NewTextInput(&o.Number)) }).
		Table(func(o *models.Order) *table.Table { return table.New(table.NewTextColumn(&o.Number)) })
}

// OrderItemsManager lists the order lines of a product.
func OrderItemsManager() *halogen.RelationManager[models.Product, models.OrderItem, models.User] {
	return panels.NewRelationManager(func(p *models.Product) *[]models.OrderItem { return &p.OrderItems }).
		Form(func(i *models.OrderItem) *form.Form { return form.New(form.NewTextInput(&i.Quantity)) }).
		Table(func(i *models.OrderItem) *table.Table { return table.New(table.NewTextColumn(&i.Quantity)) })
}

// TagsManager lists the tags of a product.
func TagsManager() *halogen.RelationManager[models.Product, models.Tag, models.User] {
	return panels.NewRelationManager(func(p *models.Product) *[]models.Tag { return &p.Tags }).
		Form(func(t *models.Tag) *form.Form { return form.New(form.NewTextInput(&t.Name)) }).
		Table(func(t *models.Tag) *table.Table { return table.New(table.NewTextColumn(&t.Name)) })
}

func severalTabs(products *halogen.Resource[models.Product, models.User]) {
	//#region resources/managing-relationships/several
	products.RelationManagers(OrderItemsManager(), TagsManager())
	//#endregion resources/managing-relationships/several
}

func loading(products *halogen.Resource[models.Product, models.User]) {
	//#region resources/managing-relationships/eager
	products.RelationManagers(
		OrderItemsManager().Eager(),
		TagsManager().HiddenOn(schema.OperationEdit),
	)
	//#endregion resources/managing-relationships/eager
}

func grouped(products *halogen.Resource[models.Product, models.User]) {
	//#region resources/managing-relationships/group
	products.RelationManagers(
		halogen.NewRelationGroup("Catalog", OrderItemsManager(), TagsManager().Eager()).
			Icon(schema.IconTags),
	)
	//#endregion resources/managing-relationships/group
}

func formTab(customers *halogen.Resource[models.Customer, models.User]) {
	//#region resources/managing-relationships/combine
	customers.
		RelationManagers(OrdersManager()).
		CombineRelationManagersWithFormTabs()
	//#endregion resources/managing-relationships/combine
}

// SlidingOrdersManager opens the form of an order beside the customer's page.
func SlidingOrdersManager() *halogen.RelationManager[models.Customer, models.Order, models.User] {
	return panels.NewRelationManager(func(c *models.Customer) *[]models.Order { return &c.Orders }).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		//#region resources/managing-relationships/slide-over
		HeaderActions(action.NewCreateAction().SlideOver().ModalWidth(schema.WidthLG)).
		//#endregion resources/managing-relationships/slide-over
		Form(func(o *models.Order) *form.Form {
			return form.New(
				form.NewTextInput(&o.Number).Required().MaxLength(20),
				form.NewTextInput(&o.Total).Prefix("$").Required(),
				form.NewTextInput(&o.ShippingCountry).Required(),
				form.NewDateTimePicker(&o.PlacedAt).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Prefix("#"),
				table.NewTextColumn(&o.Total).Money("USD"),
			)
		})
}

var panels = halogen.For[models.User]()

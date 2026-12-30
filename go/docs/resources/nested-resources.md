# Nested Resources

Give related records their own list, create and edit pages under the record that owns them.

## Introduction

A nested resource has its pages under a parent record. For example, the items of order 10263 are at `/admin/orders/10263/order-items`, and each item has its own Edit page.

A [relation manager](managing-relationships.md) also shows related records, but opens its forms over the parent's page. That works well for a short form. If the form is long, or your team needs to share a link to one item, use a nested resource. You may also use both, since a manager can show the [nested list](#list-the-records-in-a-relation-manager).

## Nesting a resource under its parent

Call `ParentResource` with the parent's resource and the relationship on the child that leads to it:

```go title="admin/order_items.go" preview="The items of one order with their product, quantity and price each."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// OrderItems lists the lines of an order.
func OrderItems(orders *halogen.Resource[models.Order, models.User]) *halogen.Resource[models.OrderItem, models.User] {
	return panels.NewResource[models.OrderItem]().
		ParentResource(orders, func(i *models.OrderItem) **models.Order { return &i.Order }).
		NavigationLabel("Items").
		Policy(halogen.Policy[models.OrderItem, models.User]{
			ViewAny: policies.ViewAnyOrderItems,
			Create:  policies.CreateOrderItem,
			Update:  policies.UpdateOrderItem,
			Delete:  policies.DeleteOrderItem,
		}).
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(
				form.NewSelect(&i.ProductID).
					Relationship(&i.Product, &i.Product.Name).
					Label("Product").
					Searchable().
					Required(),
				form.NewTextInput(&i.Quantity).Required().MinValue(1),
				form.NewTextInput(&i.UnitPrice).Prefix("$").Required().MinValue(0),
			)
		}).
		Table(func(i *models.OrderItem) *table.Table {
			return table.New(
				table.NewTextColumn(&i.Product.Name).Label("Product"),
				table.NewTextColumn(&i.Quantity).Numeric(0),
				table.NewTextColumn(&i.UnitPrice).Label("Each").Money("USD"),
			)
		})
}

```

The list only has the items of that order. When your team creates an item, Halogen fills in the order, so the form needs no order field.

Register both resources in the panel. A nested resource doesn't appear in the sidebar, because its list only makes sense for one order. Link to it from the order's pages instead.

## Linking from the parent's pages

Add the nested resource to the order's [sub-navigation](record-pages.md) using `Resource`. The list then appears beside the order's View and Edit pages:

```go title="admin/panel.go"
orders.RecordSubNavigation(
	panels.NewSubNavigation[models.Order]().View().Edit().Resource(items),
)
```

### Showing a count

You may show the number of items beside the link using the `ParentNavigationBadgeFunc` method. On a nested resource, the function also receives the parent record:

```go title="admin/panel.go"
items.ParentNavigationBadgeFunc(func(ctx context.Context, _ *models.User, order *models.Order) (*schema.NavigationBadge, error) {
	lines, err := model.Related[models.OrderItem](order).Count(ctx)
	if err != nil || lines == 0 {
		return nil, err
	}

	return &schema.NavigationBadge{Label: strconv.Itoa(lines)}, nil
})
```

### Linking from elsewhere

The address of an item needs its order too. Name the order using `Under`, then ask for the page you want:

```go title="admin/links.go"

// ItemsURL returns the URL of the list of an order's items.
func ItemsURL(ctx context.Context, items *Resource[models.OrderItem], order *models.Order) (string, error) {
	return items.Under(order).IndexURL(ctx)
}

```

The other pages work [as on any resource](labels-and-urls.md#linking). Your team can also find an item in the command palette if you [include nested records in search](global-search.md#include-nested-records).

## Showing the nested list on the parent's page

You may also show the items below the order's form, without writing a second form and table. Pass the nested resource to `NewResourceRelationManager`:

```go title="admin/orders.go"
orders.RelationManagers(halogen.NewResourceRelationManager(items))
```

The manager uses the nested resource's table, buttons and policy. Its tab shows the resource's navigation label and icon. If the resource keeps a [trash](deleting-records.md), deleted items stay on the nested list, under its trash filter.

You may load it with the page or leave it out of one page, as with [any manager](managing-relationships.md#loading-a-table-with-the-page). Call these methods on the manager:

```go title="admin/orders.go"
orders.RelationManagers(
	halogen.NewResourceRelationManager(items).Eager().HiddenOn(schema.OperationEdit),
)
```

## Understanding who can open a nested page

To open a nested page, a user must be able to reach the parent. If the parent isn't in its resource's scope, the response is `404`. If the user may not view it, the response is `403`.

The nested resource's own policy decides what the user can do with an item. An item opened under another order also returns `404`, so changing the number in the address doesn't reach it.

## What a nested resource can't do

A nested resource depends on one parent record, so some options don't apply:

- You can nest one level deep. A nested resource can't be the parent of another.
- It can't have [lenses](lenses.md) or a [cluster](../panels/navigation.md).
- It can't be a [simple resource](listing-records.md#simple-resources), since its records have their own pages.
- It needs a slug that no other resource under the same parent uses. The slug can't be a word that a record's address already uses, such as `edit` or `create`.

If you break one of these rules, the panel doesn't start. The error names the option to remove.

## Available methods

These methods place a resource under a parent and link to it.

| Option | Method | Does |
|---|---|---|
| Parent | `ParentResource` | Nest the resource through the child's relationship. |
| Sub-navigation | `SubNavigation.Resource` | Link to the list from the parent's pages. |
| Count | `ParentNavigationBadgeFunc` | Show a badge for this parent. |
| URL | `Under` | Name the parent when you link to a nested page. |
| Manager | `NewResourceRelationManager` | Show the nested list on the parent's page. |
| Loading | `Eager` | Send the manager's table with the page. |
| Visibility | `HiddenOn` | Leave the manager out of Edit or View. |

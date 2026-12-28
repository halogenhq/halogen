# Nested Resources

Give related records their own list, create and edit pages under the record that owns them.

## Introduction

A nested resource has its pages under a parent record. For example, the items of order 10263 are at `/admin/orders/10263/order-items`, and each item has its own Edit page.

A [relation manager](managing-relationships.md) also shows related records, but opens its forms over the parent's page. That works well for a short form. If the form is long, or your team needs to share a link to one item, use a nested resource. You may also use both, since a manager can show the [nested list](#list-the-records-in-a-relation-manager).

## Nesting a resource under its parent

Set `parent` to the parent's resource and `parent_relationship` to the relationship on the child that leads to it:

```rs title="src/admin/resources/order_items.rs" preview="The items of one order with their product, quantity and price each."
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{OrderItem, Product};

#[halogen::resource(
    model = OrderItem,
    policy = OrderItemPolicy,
    parent = OrderResource,
    parent_relationship = OrderItem::order,
    navigation_label = "Items"
)]
impl halogen::ResourceHooks for OrderItemResource {
    fn form(form: Form<OrderItem>) -> Form<OrderItem> {
        form.components((
            Select::relationship(OrderItem::product_id, Product::name)
                .label("Product")
                .searchable()
                .required(),
            TextInput::new(OrderItem::quantity).required().min_value(1),
            TextInput::new(OrderItem::unit_price)
                .prefix("$")
                .required()
                .min_value(0.0),
        ))
    }

    fn table(table: Table<OrderItem>) -> Table<OrderItem> {
        table.columns((
            TextColumn::relationship(OrderItem::product, Product::name)
                .label("Product"),
            TextColumn::new(OrderItem::quantity).numeric(0),
            TextColumn::new(OrderItem::unit_price)
                .label("Each")
                .money("USD"),
        ))
    }
}
```

The list only has the items of that order. When your team creates an item, Halogen fills in the order, so the form needs no order field.

Register both resources in the panel. A nested resource doesn't appear in the sidebar, because its list only makes sense for one order. Link to it from the order's pages instead.

## Linking from the parent's pages

Add the nested resource to the order's [sub-navigation](record-pages.md) using `resource`. The list then appears beside the order's View and Edit pages:

```rs title="src/admin/resources/orders.rs"
fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
    pages.view().edit().resource::<OrderItemResource>()
}
```

### Showing a count

You may show the number of items beside the link using the `navigation_badge` method. On a nested resource, the function also receives the parent record:

```rs title="src/admin/resources/order_items.rs"
async fn navigation_badge(
    _user: &User,
    order: &Order,
) -> laravel::Result<Option<Badge>> {
    let lines = order.items().count().await?;
    Ok((lines > 0).then(|| Badge::new(lines)))
}
```

### Linking from elsewhere

The address of an item needs its order too. Pass the order's route key as the first argument of `url`:

```rs title="src/admin/links.rs"
pub fn items_url(order: &Order) -> laravel::Result<String> {
    OrderItemResource::url(&order.number, ResourcePage::Index)
}
```

The other pages work [as on any resource](labels-and-urls.md#linking). Your team can also find an item in the command palette if you [include nested records in search](global-search.md#include-nested-records).

## Showing the nested list on the parent's page

You may also show the items below the order's form, without writing a second form and table. Call `resource` in `relation_managers`:

```rs title="src/admin/resources/orders.rs"
fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
    managers.resource::<OrderItemResource>()
}
```

The manager uses the nested resource's table, buttons and policy. Its tab shows the resource's navigation label and icon. If the resource keeps a [trash](deleting-records.md), deleted items stay on the nested list, under its trash filter.

You may load it with the page or leave it out of one page, as with [any manager](managing-relationships.md#loading-a-table-with-the-page). Use `resource_with` in place of `resource` to change these options:

```rs title="src/admin/resources/orders.rs"
fn relation_managers(
    managers: RelationManagers<OrderResource>,
) -> RelationManagers<OrderResource> {
    managers.resource_with::<OrderItemResource>(|items| {
        items.eager().hidden_on(Operation::Edit)
    })
}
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

If you break one of these rules, the code doesn't compile or the panel doesn't start. The error names the option to remove.

## Available methods

These methods place a resource under a parent and link to it.

| Option | Method | Does |
|---|---|---|
| Parent | `parent`, `parent_relationship` | Nest the resource through the child's relationship. |
| Sub-navigation | `SubNavigation::resource` | Link to the list from the parent's pages. |
| Count | `navigation_badge` | Show a badge for this parent. |
| URL | `url` | Name the parent when you link to a nested page. |
| Manager | `resource`, `resource_with` | Show the nested list on the parent's page. |
| Loading | `eager` | Send the manager's table with the page. |
| Visibility | `hidden_on` | Leave the manager out of Edit or View. |

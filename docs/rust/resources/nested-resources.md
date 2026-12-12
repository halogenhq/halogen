---
title: Nest a resource under its parent
description: Place related records beneath a parent's URL, with full pages, typed links, a badge on the parent's sub-navigation and parent-scoped authorization.
type: how-to
related:
  - resources/record-pages
  - resources/relation-managers
  - resources/linking
  - resources/global-search
  - testing/smoke-tests
prerequisites:
  - resources
filament: Nested resource
---

Give child records their own List, Create, Edit and View pages under their parent record's URL, with the parent's breadcrumbs and sub-navigation around them.

Use a [relation manager](relation-managers.md) for short modal edits beside the parent's form. Choose nesting when the child records need pages of their own. [Resources](index.md) explains the shared record workflow.

## Declare the parent relationship

Name the parent resource and the child's belongs-to relationship together, then list the nested resource in the parent's record sub-navigation:

```rust,standalone_crate {title="src/admin/resources/order_items.rs"}
# use app::*;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Badge, SubNavigation};
use laravel::auth::policy;

use crate::models::{Order, OrderItem, OrderPolicy, Product, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }

    /// An order's pages: the order, its editing, and its lines.
    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages.view().edit().resource::<OrderItemResource>()
    }
}

/// The lines of an order, under the order's URL and breadcrumbs.
#[halogen::resource(
    model = OrderItem,
    policy = OrderItemPolicy,
    parent = OrderResource,
    parent_relationship = OrderItem::order,
    navigation_label = "Items"
)]
impl OrderItemResource {
    /// The order's lines, counted on its Items item.
    async fn navigation_badge(_user: &User, order: &Order) -> laravel::Result<Option<Badge>> {
        let lines = order.items().count().await?;
        Ok((lines > 0).then(|| Badge::new(lines)))
    }

    fn form(form: Form<OrderItem>) -> Form<OrderItem> {
        form.components((
            Select::relationship(OrderItem::product_id, Product::name)
                .label("Product")
                .searchable()
                .required(),
            TextInput::new(OrderItem::quantity).required().min_value(1),
            TextInput::new(OrderItem::unit_price).prefix("$").required().min_value(0.0),
        ))
    }

    fn table(table: Table<OrderItem>) -> Table<OrderItem> {
        table.columns((
            TextColumn::relationship(OrderItem::product, Product::name).label("Product"),
            TextColumn::new(OrderItem::quantity).numeric(0),
            TextColumn::new(OrderItem::unit_price).label("Each").money("USD"),
        ))
    }
}

/// The team changes an order's lines while it hasn't shipped.
pub struct OrderItemPolicy;

#[policy]
impl OrderItemPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _item: &OrderItem) -> bool {
        true
    }

    pub fn delete(_user: &User, _item: &OrderItem) -> bool {
        true
    }
}
# fn main() {}
```

Register both resources on the panel. A `parent_relationship` of another model fails to compile. The parent's record pages gain the **Items** item, which the user sees when the parent's `view` and the nested resource's `view_any` allow it.

## Follow parent-scoped routes

| Page | URL |
|---|---|
| List | `/admin/orders/10263/order-items` |
| Create | `/admin/orders/10263/order-items/create` |
| View | `/admin/orders/10263/order-items/{key}` |
| Edit | `/admin/orders/10263/order-items/{key}/edit` |

Every endpoint of the list and its records answers under the same prefix: the record and bulk actions, the editable cells, the exports and imports, the saved views, the uploads, the form's live state and form actions, the select options, the relation managers and the record pages. `/admin/orders/10263/order-items/bulk-actions/delete` deletes a selection of that order's lines, and `/admin/orders/10263/order-items/41/columns/quantity` writes one cell.

Each request resolves the parent first: the order must be inside its resource's scope and tenant, and the user must pass its `view`. Then the child's own ability runs, over the parent's related records alone. A line asked for under another order answers `404`, and so does the nested resource's slug without a parent, as `/admin/order-items`: a nested resource has no pages of its own. A create fills the parent's foreign key whatever the input holds, and a nested declaration refuses `create_record`.

Typed links take the parent key first: `OrderItemResource::url(&order.number, ResourcePage::Index)`. Breadcrumbs lead through the parent's list and record. [Link to resources and records](linking.md) lists the helpers.

## Count records on the parent's sub-navigation

A nested resource's `navigation_badge` takes the user and the parent record, so it counts under the record whose page shows it. Its badge sits on the nested resource's item of the parent's sub-navigation, on the parent's View and Edit pages, on the nested list and on the parent's relation and record pages. It may be `async`, and the page loads it after it shows, as the deferred prop `subNavigationBadges`, so the count holds up no visit. A user whom the nested resource's `view_any` denies sees no badge.

In a panel that [broadcasts](../realtime/live-data.md), the badges follow the nested records under their parent: a write of one of the order's lines, from any browser or job, reloads them on each page of the order that shows them, as it reloads the navigation's badges.

A badge that takes the user alone fails to compile, since a nested resource has no item of its own to count for:

```text
a nested resource's badge shows on its parent record's sub-navigation, so its `navigation_badge` takes the parent record too: `fn navigation_badge(user: &User, parent: &<OrderResource as ModelResource>::Model) -> Option<Badge>`
```

## Retain parent context in other operations

The parent boundary reaches every part that a resource of its own has. A header or footer widget's [`Context::scope`](../widgets/index.md) narrows a query of the nested model to the parent record's records on the nested list's pages. An export writes the parent record's records, and a queued export, import or action binds the same parent again in its job, under the same checks. Child query hooks and validation narrow work within that boundary.

The table's saved views belong to the declared path `orders/order-items`, so a view that a user saves under one order applies under every order. The view keeps the list's search, filters and sort, never the parent's key.

[Global search](global-search.md#include-nested-records) finds a nested resource's records under every parent record that the user reaches through the parent's resource, makes the same parent `view` check as each page, and links each result under its parent.

## Check configuration and indexes

Nested resources have no item in the sidebar. They refuse `navigation = true`, `simple`, `cluster` and `soft_deletes`. Their slug can't be `create` or one of a record's own route segments, `edit`, `columns`, `fields`, `actions`, `relations`, `discussion`, `access-tokens` and `ai-clients`; the panel fails to boot with the resource's name:

```text
OrderItemResource's slug `create` is one of its parent record's own routes: give it another
```

A nested resource nests one level deep: its parent is a resource of its own, and a parent that is nested itself fails the boot too. Its own record sub-navigation lists its View, Edit, relation and record pages. [Resource boot errors](../reference/boot-resources.md#nested-resources) lists the checks.

Index the parent foreign key that every child query filters on, such as `order_items(order_id)`. Tenant-owned data also needs an index that serves its tenant boundary. [The doctor](../deployment/doctor.md) reports unsupported nested sort paths.

## See also

- How-to: [Add pages under a record](record-pages.md)
- How-to: [Make records findable from global search](global-search.md)
- How-to: [Keep lists, records and widgets live](../realtime/live-data.md)
- Reference: [Resource boot errors](../reference/boot-resources.md)
- Testing: [Write a smoke test](../testing/smoke-tests.md)
- Testing: [Test resource pages and writes](../testing/resources.md)

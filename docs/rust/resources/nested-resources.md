---
title: Nest a resource under its parent
description: Place related records beneath a parent’s URL, with full pages, typed links and parent-scoped authorization.
type: how-to
related:
  - resources/relation-managers
  - resources/record-pages
  - resources/linking
  - resources/global-search
  - testing/smoke-tests
prerequisites:
  - resources
filament: Nested resource
roadmap: [P50]
---

Give child records full List, Create, Edit and View pages under their parent record's URL.

Use a [relation manager](relation-managers.md) for short modal edits. Choose nesting when child records need their own pages. [Resources](index.md) explains the shared record workflow.

## Declare the parent relationship

Name the parent resource and the child's belongs-to relationship together, then register the nested list in parent sub-navigation:

```rust,standalone_crate {title="src/admin/resources/order_items.rs"}
# use app::*;
use halogen::SubNavigation;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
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

Register both resources on the panel. A relationship targeting a different model fails compilation. The parent gains its **Items** destination.

## Follow parent-scoped routes

| Page | URL |
|---|---|
| List | `/admin/orders/10263/order-items` |
| Create | `/admin/orders/10263/order-items/create` |
| View | `/admin/orders/10263/order-items/{key}` |
| Edit | `/admin/orders/10263/order-items/{key}/edit` |

Typed links take the parent key first: `OrderItemResource::url(&order.number, ResourcePage::Index)`. Breadcrumbs lead through the parent's list and record.

Each request finds the parent inside its scope and tenant, checks parent View, then checks the child's operation. A child requested under another parent returns `404`. Creation supplies the parent foreign key regardless of submitted values; nested declarations reject `create_record`.

## Retain parent context in other operations

The boundary also reaches actions, bulk actions, imports, exports, managers, widgets and sub-navigation. It accompanies live form requests, uploads, relationship options, editable cells and saved views. Child query hooks and validation narrow work within that boundary.

[Global search](global-search.md#include-nested-records) finds a nested resource's records under every parent record that the user reaches through the parent's resource, makes the same parent View check as each page, and links each result under its parent.

## Reuse the declaration in a manager

A manager or relation page can use the nested resource's table and policy:

```rust,ignore {title="src/admin/resources/orders.rs"}
RelationManager::resource::<OrderItemResource>()
```

Both entry points restrict records to the same parent. Test an item belonging to another order from either route.

## Check configuration and indexes

Nested resources have no standalone navigation item. They reject `navigation = true`, `simple`, `cluster` and `soft_deletes`. Their slug must avoid `create` and built-in parent record routes; collisions fail boot.

Index the parent foreign key used by every child query, such as `order_items(order_id)`. Tenant-owned data also needs an index serving its tenant boundary. [The doctor](../deployment/doctor.md) reports unsupported nested sort paths.

## See also

- How-to: [Add pages under a record](record-pages.md)
- How-to: [Make records findable from global search](global-search.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)

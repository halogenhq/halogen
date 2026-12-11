---
title: Nest a resource under its parent
description: Place related records beneath a parent’s URL, with full pages, typed links and parent-scoped authorization.
type: how-to
related:
  - resources/relation-managers
  - resources/record-pages
  - resources/linking
  - testing/smoke-tests
prerequisites:
  - resources
filament: Nested resource
roadmap: [P50]
---

Give related records full pages beneath their parent, such as an order's items at `/admin/orders/10263/order-items`.

Before you start: use a [relation manager](relation-managers.md) when modal editing on the parent is sufficient. Nest the resource when each related record needs its own pages.

## Nest the resource

Name the parent resource and the child's belongs-to relation, then add the nested list to the parent's sub-navigation:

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

Register both resources with the panel. `parent_relationship` must target the parent resource's model; a different model fails compilation. The parent's record pages gain an **Items** link.

## Know the URLs

| Page | URL |
|---|---|
| List | `/admin/orders/10263/order-items` |
| Create | `/admin/orders/10263/order-items/create` |
| View | `/admin/orders/10263/order-items/{key}` |
| Edit | `/admin/orders/10263/order-items/{key}/edit` |

Breadcrumbs lead through the parent's list and record. The typed URL helper takes the parent key first: `OrderItemResource::url(&order.number, ResourcePage::Index)`. See [Link to a resource's pages](linking.md).

## Know how the parent guards its records

Each request finds the parent inside its [resource scope](scoping.md) and tenant, then checks the parent's View ability. The nested policy authorizes the requested child operation.

Child queries are restricted to that parent. Asking for an item beneath a different order answers `404`. Creation supplies `order_id` on the server regardless of submitted input, so a nested resource doesn't accept `create_record`.

## Use everything a resource has

Parent context accompanies nested requests for list actions, bulk actions, exports, imports, relation managers, sub-navigation and widgets. It also accompanies live fields, form actions, uploads, selects, editable cells and saved views. These operations retain the same parent checks as the record pages.

The resource's query, rules and hooks apply inside the parent boundary. [Smoke-test every resource](../testing/smoke-tests.md) covers `assert_resource_smoke`, including the parent fixture used for nested pages.

## Reuse the nested resource in a manager

Point a relation manager or relation page at the nested resource to share its table, actions and policy:

```rust,ignore {title="src/admin/resources/orders.rs"}
RelationManager::resource::<OrderItemResource>()
```

Both interfaces use its parent-scoped records. A child belonging to another parent answers `404` from either interface.

## Know what a nested resource can't be

A nested resource has full pages under its parent and no navigation item. `navigation = true`, `simple`, `cluster` and `soft_deletes` therefore fail compilation.

Its slug must avoid `create` and the parent's record routes: `edit`, `actions`, `columns`, `relations` and `discussion`. A collision prevents boot.

## Index the parent's key

Index the foreign key used on every nested query, such as `order_items(order_id)`. For column-owned tenant records, include the tenant column too, in either order. [`halogen:doctor`](../production/doctor.md) reports nested sort paths without a supporting index.

## See also

- How-to: [Manage related records](relation-managers.md)
- How-to: [Add pages under a record](record-pages.md)
- Reference: [`#[halogen::resource]`](resource-attribute.md)
- Testing: [Test resource pages and writes](../testing/resources.md)

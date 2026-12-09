---
title: Nest a resource under its parent
description: Give records that belong to another record full pages of their own under the parent's URL, scoped and authorized through the parent.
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

Give an order's lines pages of their own under the order, at `/admin/orders/10263/order-items`, with a full form, a View page and actions on each line.

Before you start: a [relation manager](relation-managers.md) edits related records in modals on the parent's page, which suits most relations. Nest a resource when the related records need pages of their own.

## Nest the resource

`parent` names the parent's resource, and `parent_relationship` the nested model's `#[belongs_to]` relation to the parent's model. The parent lists the nested resource in its `record_sub_navigation`:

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

`parent_relationship` must relate the parent's model, so a relation to any other model fails to compile. Register both resources with the panel. The order's sub-navigation gains **Items**, which opens the lines' list.

## Know the URLs

Every page of a nested resource lives under a record of its parent, with the parent's list and record at the head of its breadcrumbs:

| Page | URL |
|---|---|
| The list | `/admin/orders/10263/order-items` |
| The create page | `/admin/orders/10263/order-items/create` |
| The View page | `/admin/orders/10263/order-items/{key}` |
| The edit page | `/admin/orders/10263/order-items/{key}/edit` |

The nested resource's `url` takes the parent's route key first, as `OrderItemResource::url(&order.number, ResourcePage::Index)` for an order's **Items** page ([Link to a resource's pages](linking.md)).

## Know how the parent guards its records

The parent record comes first on every request:

1. The request finds the parent within the parent resource's [scope](scoping.md), and in its tenant's records in a panel with tenants. Any other key is a `404`.
2. The user must be allowed to view the parent under the parent's policy.
3. The nested resource's own policy authorizes the list, the record or the write.

The nested resource then reaches only the parent's related records, so a line asked for under another order is a `404`. A create writes the line's `order_id` itself, whatever the form sends, which is why a nested resource takes no `create_using`. Its `query` scope, rules, hooks and actions work as a resource's do.

## Use everything a resource has

A nested resource's requests carry its parent record, so it has the parts of a resource that call the panel back: bulk actions and the list's header actions, an export and an import, relation managers and a sub-navigation of its own, widgets, live fields, form actions, uploads, relationship selects such as the product above, editable cells and saved views. Each of them runs under the parent record, with the same guard.

`assert_resource_smoke` covers a nested resource as it covers any other: it creates a parent record and opens each page under it ([Smoke-test every resource](../testing/smoke-tests.md)).

## Reuse the nested resource in a manager

A relation manager, or a relation page, over a relationship that a nested resource owns uses that resource's parent-scoped table, actions and policy instead of a relationship query of its own. It names the nested resource:

```rust,ignore {title="src/admin/resources/orders.rs"}
RelationManager::resource::<OrderItemResource>()
```

The lines on the order's page and on its **Items** page then show and do the same, and a forged line of another order is a `404` from both.

## Know what a nested resource can't be

Its list is one of the parent record's pages, so it has no item in the navigation, and `navigation = true` fails to compile. It has full pages and lives under its parent, so `simple`, `cluster` and `soft_deletes` fail to compile on it too. The panel won't boot when its slug is `create` or one of the record's own routes, `edit`, `actions`, `columns`, `relations` or `discussion`, which the parent record's URLs take.

## Index the parent's key

Each query of a nested list filters by the parent's key, so it needs an index that leads with it, such as `order_items(order_id)`. [`halogen:doctor`](../production/doctor.md) reports a nested list's sort that finds none. A column-owned nested resource under tenants leads with the tenant's column as well, in either order.

## See also

- How-to: [Manage related records](relation-managers.md)
- How-to: [Add pages under a record](record-pages.md)
- Reference: [`#[halogen::resource]`](resource-attribute.md)
- Testing: [Test resource pages and writes](../testing/resources.md)

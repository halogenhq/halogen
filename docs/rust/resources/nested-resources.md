---
title: Nest a resource under its parent
description: Place related records beneath a parent's URL, with full pages, typed links, a badge on the parent's sub-navigation, a manager on its pages and parent-scoped authorization.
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

Give order items [resource pages](index.md) of their own under each order. The order supplies the URL's prefix, the breadcrumbs and the sub-navigation. For short edits in a modal beside the order, take a [relation manager](relation-managers.md) instead, or [list the nested resource in a manager](#list-the-records-in-a-relation-manager) on the order's pages.

## Declare the parent relationship

Declare both resources and the item's policy together. Add `OrderItemResource` after View and Edit in `OrderResource::record_sub_navigation`. On the child, pair `parent = OrderResource` with `parent_relationship = OrderItem::order`.

::include[../../../rust/examples/shop/docs/resources-structure/src/nested_resources.rs#resources/nested-resources/1]{meta='title="src/admin/resources/order_items.rs"'}

Register both resources on the panel. The relationship must be the child model's, or compilation fails. A user needs access to the order and the item's `view_any` to see **Items**.

The example's item policy allows every operation. To keep shipped orders as they are, check the order's status before allowing a write. The product, quantity and unit price fields impose no shipment rule.

## Follow parent-scoped routes

| Page | URL |
|---|---|
| List | `/admin/orders/10263/order-items` |
| Create | `/admin/orders/10263/order-items/create` |
| View | `/admin/orders/10263/order-items/{key}` |
| Edit | `/admin/orders/10263/order-items/{key}/edit` |

Every request of the child takes that prefix. Append `/bulk-actions/delete` to the list's URL to delete the selected lines, or `/41/columns/quantity` to update one cell. The prefix applies to uploads, form requests, options, saved views, relation managers and record pages too.

Halogen finds the order in its tenant and query scope and checks View access, then checks the operation on the items of that order. An item of another order is a `404`, and so is `/admin/order-items` on its own. A create sets the parent's key on the server, so the child takes no `create_record`.

Pass the parent's key first in [typed links](linking.md), as in `OrderItemResource::url(&order.number, ResourcePage::Index)`.

## Count records on the parent's sub-navigation

`parent = OrderResource` makes the order's model the `Parent` of the child's `ResourceHooks`, so the `async` hook `navigation_badge` takes the user and the order. The example counts the order's lines and returns `None` for an empty order. When the child's query narrows the rows further, apply that restriction to the count too.

The deferred `subNavigationBadges` prop loads after the page. The count follows **Items** on the order's View, Edit, relation and record pages and on the nested list, and denying `view_any` hides it. With [broadcasting](../../panels/realtime.md#live-data), a change of a line refreshes the order's badges on the open pages.

## List the records in a relation manager

To show an order's lines on its own Edit and View pages as well, add the nested resource to the order's `relation_managers` with `RelationManagers::resource`. The manager takes the nested list's table, actions and policy, under the order, so the **Items** tab and `/admin/orders/10263/order-items` show the same lines and run the same writes.

::include[../../../rust/examples/shop/docs/resources-structure/src/nested_resources.rs#resources/nested-resources/relation-manager]{meta='title="src/admin/resources/orders.rs"'}

The manager is named for the nested resource's slug in snake case, here `order_items`, which names its tab, its `?relation=order_items` and its endpoints under `/admin/orders/10263/relations/order_items`. Its tab takes the nested resource's navigation label and icon. Its header creates a line in a modal when the item's `create` allows it, and offers **Export** and **Import** when the nested resource declares them. A line of another order is a `404` from the manager too.

The nested resource must name `OrderResource` as its `parent`, or `resource::<OrderItemResource>()` doesn't compile. The panel's one resource of the items must be that nested resource, or the boot check names the manager and the resource it found instead.

When the order's edit form writes the lines already, as a [has-many repeater](../../forms/repeater.md) does, show the manager on the View page alone with `resource_with::<OrderItemResource>(|items| items.hidden_on(Operation::Edit))`.

## Retain parent context in other operations

On the nested list, a [widget's](../../widgets/index.md) `Context::scope` narrows the child's query to the order. An export holds that order's lines alone. Queued exports, imports and actions find the parent again in their job and repeat the checks.

Saved views belong to `orders/order-items`. A view leaves out the parent's key, so a user reuses its search, filters and sort on another order.

[Global search](global-search.md#include-nested-records) finds items across the orders the user reaches, and each link holds its order's key.

## Check configuration and indexes

Nesting goes one level deep. The child arranges its own View, Edit, relation and record pages. It has no sidebar item and refuses `navigation = true`, `simple`, `cluster` and `soft_deletes`.

Avoid the [reserved record segments](labels-and-urls.md#avoid-the-panels-own-paths) and `create`. The boot check names the resource that takes one.

```text
OrderItemResource's slug `create` is one of its parent record's own routes: give it another
```

Index the foreign key, here `order_items(order_id)`, and the tenant's condition for data that a tenant owns. [The doctor](../deployment/doctor.md) checks the nested sort paths.

## See also

- How-to: [Add pages under a record](record-pages.md)
- How-to: [Manage related records](relation-managers.md)
- Reference: [Resource boot errors](../reference/boot-resources.md)
- Testing: [Test resource pages and writes](../testing/resources.md)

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

Give order items their own [resource pages](index.md) under each order. The order supplies the URL prefix, breadcrumbs and sub-navigation. For short edits in a modal beside the order, use a [relation manager](relation-managers.md).

## Declare the parent relationship

Declare both resources and the item policy together. Add `OrderItemResource` after View and Edit in `OrderResource::record_sub_navigation`. On the child, pair `parent = OrderResource` with `parent_relationship = OrderItem::order`.

::include[../../../rust/examples/shop/docs/resources-structure/src/nested_resources.rs#resources/nested-resources/1]{meta='title="src/admin/resources/order_items.rs"'}

Register both resources on the panel. The relationship must belong to the child model or compilation fails. Users need access to the order and the item's `view_any` to see **Items**.

The example's item policy allows every operation. To prevent changes after shipment, check the order's status before allowing writes. The product, quantity and unit price fields impose no shipment rule.

## Follow parent-scoped routes

| Page | URL |
|---|---|
| List | `/admin/orders/10263/order-items` |
| Create | `/admin/orders/10263/order-items/create` |
| View | `/admin/orders/10263/order-items/{key}` |
| Edit | `/admin/orders/10263/order-items/{key}/edit` |

Every child request uses that prefix. For example, append `/bulk-actions/delete` to the list URL to delete selected lines, or `/41/columns/quantity` to update one cell. The prefix also applies to uploads, form requests, options, saved views, relation managers and record pages.

Halogen resolves the order within its tenant and query scope and checks View access. It then checks the operation on items belonging to that order. A mismatched order and item return `404`, as does `/admin/order-items` on its own. Creation sets the parent key on the server and rejects a `create_record` override.

Pass the parent key first in [typed links](linking.md), as in `OrderItemResource::url(&order.number, ResourcePage::Index)`.

## Count records on the parent's sub-navigation

The example's async `navigation_badge` counts the order's lines. It returns `None` for an empty order. If your child query limits rows further, apply that restriction to the count too.

The deferred `subNavigationBadges` prop loads after the page. The count follows **Items** on the order's View, Edit, relation and record pages and the nested list. Denying `view_any` hides it. With [broadcasting](../realtime/live-data.md), a line change refreshes the order's badges across open pages.

Omitting the parent argument fails compilation.

```text
a nested resource's badge shows on its parent record's sub-navigation, so its `navigation_badge` takes the parent record too: `fn navigation_badge(user: &User, parent: &<OrderResource as ModelResource>::Model) -> Option<Badge>`
```

## Retain parent context in other operations

On the nested list, a [widget's](../widgets/index.md) `Context::scope` restricts the child query to that order. Exports include its lines alone. Queued exports, imports and actions resolve the parent and repeat the checks in the job.

Saved views belong to `orders/order-items`. A user can reuse search, filters and sorting on another order because the view omits the parent key.

[Global search](global-search.md#include-nested-records) can find items across accessible orders. Each link includes the matching order's key.

## Check configuration and indexes

Nesting goes one level deep. The child can arrange its own View, Edit, relation and record pages. It has no sidebar item and rejects `navigation = true`, `simple`, `cluster` and `soft_deletes`.

Avoid [reserved record segments](labels-and-urls.md#avoid-the-panels-own-paths) and `create`. Boot identifies the conflicting resource.

```text
OrderItemResource's slug `create` is one of its parent record's own routes: give it another
```

Index the foreign key, here `order_items(order_id)`. For tenant-owned data, cover the tenant condition too. Run [the doctor](../deployment/doctor.md) to check nested sort paths.

## See also

- How-to: [Add pages under a record](record-pages.md)
- How-to: [Keep lists, records and widgets live](../realtime/live-data.md)
- Reference: [Resource boot errors](../reference/boot-resources.md)
- Testing: [Test resource pages and writes](../testing/resources.md)

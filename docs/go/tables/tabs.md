---
title: Add tabs to a list
description: Divide a list into named tabs with typed conditions, query functions and optional count badges.
type: how-to
related:
  - tables
  - tables/saved-views
  - resources/list-page
  - testing/tables
prerequisites:
  - tables
filament: Tab
---

Put named order queues above the [orders list](index.md), and give the queues that need attention a count badge. Each tab narrows the list beside its search and filters.

## Add the tabs

`Table.Tabs` takes `table.NewTab` values. `NewTab` names each tab, which is its value in `?tab=name`. A tab's label is its name in sentence case, **To ship** for `to_ship`, unless `Label` gives other words or a catalog's label, which reads in the request's locale. `Icon` shows an icon before the label.

`Filter` takes a pointer to a field of the probe and a value, and keeps the records whose column equals it. `nil` keeps the records whose column is null. Each call adds one more condition.

::include[../../../go/examples/shop/docs/tables/tabs/admin/orders.go#tables/tabs/1]{meta='title="admin/orders.go"'}

The first tab is open until the user opens another. `?tab=pending` opens the pending queue, which narrows the list together with the search and the filters. A name in the URL that no tab has opens the default tab. The `tab` key belongs to the tabs, so a filter named `tab` reads `filter[tab]`. Two tabs of one name fail the boot with `the table has two tabs named pending: keep one`.

## Count each tab's records

`BadgeCount` shows how many records the tab keeps beside its label, and `BadgeColor` replaces the badge's gray. The list loads the counts after its rows, every counted tab in one query, however the table pages. Each count keeps to the resource's scope, its `QueryFunc` included, and to the tab's own conditions, whatever the search and the filters, and leaves out trashed records.

A [count limit](large-tables.md#stop-the-count-early) applies to the badges too. A cap of 10,000 reads at most 10,001 matches and shows **10000+** above it.

## Keep records by a condition

`Constraint` takes a pointer to a field and what its column must hold: `table.IsNull()`, `IsNotNull()`, `IsAbove(value)`, `IsAtLeast(value)`, `IsBelow(value)`, `IsAtMost(value)` or `IsOneOf(values...)`. A record stays in the tab when every `Filter` and `Constraint` of the tab holds for it. **To ship** keeps the pending and processing orders that have no shipment time:

::include[../../../go/examples/shop/docs/tables/tabs/admin/orders.go#tables/tabs/2]{meta='title="admin/orders.go"'}

## Keep records through a function [#keep-records-through-a-method]

`QueryFunc` keeps the tab's records to those of the query that its function returns, for a condition that no column holds, such as one on the time of the request. The function takes the request's context, the list's query and the panel's user, and runs after the tab's column conditions. The user argument serves a personal queue, such as the orders that one member of staff packs.

::include[../../../go/examples/shop/docs/tables/tabs/late/orders.go#tables/tabs/3]{meta='title="admin/orders.go"'}

`QueryFunc` is generic over the model and the user, so Go compiles any pair. A function over another model or another user type than the resource's fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table's late tab's function narrows a *model.Builder[Customer] for the user type *User, but the resource lists Order for *User: write it over *model.Builder[Order] and *User
```

## Open another tab first

`DefaultTab` opens the tab that it names until the user opens another, in place of the first. Here **All** opens even though **Pending** comes first. [Saved views](saved-views.md) keep the open tab.

::include[../../../go/examples/shop/docs/tables/tabs/admin/orders.go#tables/tabs/4]{meta='title="admin/orders.go"'}

A name that none of the table's tabs has fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's DefaultTab names everything, which isn't one of its tabs
```

## Test a tab

Open the list with `?tab=pending` as a member of staff, and read its table with `halogentest.ReadList`. `AssertCanSeeTableRecords` takes the route keys of the records that the tab keeps, an order's number in Shop, and `AssertCanNotSeeTableRecords` those of the records that it leaves out. Shop's seed holds hundreds of orders, so the test searches for each order's number to keep it on the first page.

::include[../../../go/examples/shop/docs/tables/tabs/tests/orders_test.go#tables/tabs/5]{meta='title="tests/orders_test.go"'}

The list page's `query.tab` prop names the open tab, and `tabCounts` holds each counted tab's count by name once the deferred load arrives. [Test tables](../testing/tables.md) covers the other list requests.

## See also

- How-to: [Keep large tables fast](large-tables.md)
- How-to: [Save and share views](saved-views.md)
- Reference: [QueryFilter](query-filter.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)

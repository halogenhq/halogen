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

Put named order queues above the [orders list](index.md), and give the queues that need attention a count badge.

## Add the tabs

`Table.Tabs` takes `table.NewTab` values, each named for its value in `?tab=name`. A tab's label is its name in sentence case, **To ship** for `to_ship`, unless `Label` gives it other words or a catalog's label, which reads in the request's locale. `Icon` shows an icon before the label.

`Filter` takes a pointer to a field of the probe and a value of the field's type, and keeps the records whose column equals it. `nil` keeps those whose column is null.

::include[../../../go/examples/shop/docs/tables/tabs/admin/orders.go#tables/tabs/1]{meta='title="admin/orders.go"'}

The open tab narrows the list together with the search and the filters. A name in the URL that no tab has opens the default tab, the first unless `DefaultTab` names another.

## Count each tab's records

`BadgeCount` shows how many records the tab keeps beside its label, and `BadgeColor` replaces the badge's gray. The list counts them after the page loads, every counted tab in one query. Each count keeps to the resource's scope, its `QueryFunc` included, and to the tab's own conditions, whatever the search and the filters.

A [count limit](large-tables.md#stop-the-count-early) applies to the badges too. A cap of 10,000 reads at most 10,001 matches and shows **10000+** above it.

## Keep records by a condition

`Constraint` takes a pointer to a field and what its column must hold: `table.IsNull()`, `IsNotNull()`, `IsAbove(value)`, `IsAtLeast(value)`, `IsBelow(value)`, `IsAtMost(value)` or `IsOneOf(values...)`. A record stays in the tab when every `Filter` and `Constraint` of the tab holds for it.

::include[../../../go/examples/shop/docs/tables/tabs/admin/orders.go#tables/tabs/2]{meta='title="admin/orders.go"'}

## Keep records through a method

`QueryFunc` keeps the tab's records to those of the query that its function returns, for a condition that no column holds, such as one on the time of the request. The function receives the request's context, the list's query and the panel's user, so it can narrow by who asks, and it combines with the tab's constraints. A function over another model or another user type than the resource's fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table's late tab's function narrows a *model.Builder[Customer] for the user type *User, but the resource lists Order for *User: write it over *model.Builder[Order] and *User
```

::include[../../../go/examples/shop/docs/tables/tabs/late/orders.go#tables/tabs/3]{meta='title="admin/orders.go"'}

## Open another tab first

`DefaultTab` opens the tab that it names until the user opens another, in place of the first. [Saved views](saved-views.md) keep the open tab. A name that none of the table's tabs has fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's DefaultTab names everything, which isn't one of its tabs
```

::include[../../../go/examples/shop/docs/tables/tabs/admin/orders.go#tables/tabs/4]{meta='title="admin/orders.go"'}

## Test a tab

Open the list with `?tab=`, and read its table with `halogentest.ReadList`. `AssertCanSeeTableRecords` takes the route keys of the records that the tab keeps, an order's number in Shop, and `AssertCanNotSeeTableRecords` those of the records that it leaves out. Shop's seed holds hundreds of orders, so the test searches for each order's number to keep it on the first page.

::include[../../../go/examples/shop/docs/tables/tabs/tests/orders_test.go#tables/tabs/5]{meta='title="tests/orders_test.go"'}

[Test tables](../testing/tables.md) covers the other list requests.

## See also

- How-to: [Keep large tables fast](large-tables.md)
- How-to: [Save and share views](saved-views.md)
- Reference: [QueryFilter](query-filter.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)

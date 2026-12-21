---
title: Add tabs to a list
description: Divide a list into named tabs with typed conditions, query closures and optional count badges.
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

`Table::tabs` takes `Tab` values. `Tab::new` names each tab, which is its value in `?tab=name`. A tab's label is its name in sentence case, **To ship** for `to_ship`, unless `Tab::label` gives other words or a catalog key, which reads in the request's locale. `icon` shows an icon before the label.

`Tab::filter` takes a model column and a value of the column's type, and keeps the records whose column equals it. On a nullable column, `None` keeps the records whose column is null. Each call adds one more condition.

::include[../../../rust/examples/shop/docs/tables/src/tabs.rs#tables/tabs/1]{meta='title="src/admin/resources/orders.rs" preview="Orders 10263, 10264 and 10265 under the tabs All, Pending, Processing and Shipped with their icons, open on All, with a count of 1 on Pending and on Processing."'}

The first tab is open until the user opens another. `?tab=pending` opens the pending queue, which narrows the list together with the search and the filters. A name in the URL that no tab has opens the default tab. The `tab` key belongs to the tabs, so a filter named `tab` reads `filter[tab]`. Two tabs of one name fail the boot with ``OrderResource's table has two tabs named `pending`: keep one``.

## Count each tab's records

`Tab::badge_count` shows how many records the tab keeps beside its label, and `badge_color` replaces the badge's gray. The list loads the counts after its rows, every counted tab in one query, however the table pages. Each count keeps to the resource's scope and the tab's own conditions, whatever the search and the filters, and leaves out trashed records.

A [count limit](large-tables.md#stop-the-count-early) applies to the badges too. A cap of 10,000 reads at most 10,001 matches and shows **10000+** above it.

## Keep records by a condition

`Tab::constraint` takes a model column and what its column must hold, an `Is` from `halogen::table`: `Is::Null`, `NotNull`, `Above(value)`, `AtLeast(value)`, `Below(value)`, `AtMost(value)` or `OneOf(values)`. A record stays in the tab when every `filter` and `constraint` of the tab holds for it. **To ship** keeps the pending and processing orders that have no shipment time:

::include[../../../rust/examples/shop/docs/tables/src/tabs.rs#tables/tabs/2]

## Keep records through a closure [#keep-records-through-a-method]

`Tab::query_with` keeps the tab's records to those of the query that its closure returns, for a condition that no column holds, such as one on the time of the request. The closure takes the model's query, `Builder<Order>`, and the panel's user, `&User`, and runs after the tab's column conditions. The user argument serves a personal queue, such as the orders that one member of staff packs.

::include[../../../rust/examples/shop/docs/tables/src/tabs.rs#tables/tabs/3]{meta='title="src/admin/resources/orders.rs"'}

Annotate the query's type, since the tab learns its model from the table only after the closure is written. A closure over another user type than the panel's fails the boot:

```text
OrderResource's `late` tab's `query_with` takes a `app::models::Customer`, but the panel's user is a `app::models::User`
```

A guest's list runs no tab closure, so a tab with one keeps no record for a guest.

## Open another tab first

`Table::default_tab` opens the tab that it names until the user opens another, in place of the first. Here **All** opens even though **Pending** comes first. [Saved views](saved-views.md) keep the open tab.

::include[../../../rust/examples/shop/docs/tables/src/tabs.rs#tables/tabs/4]{meta='preview="The Pending and All tabs with All selected above orders 10263, 10264 and 10265 and their statuses."'}

A name that none of the table's tabs has fails the boot as the table's schema is built:

```text
the table's `default_tab` names `everything`, which isn't one of its tabs
```

## Test a tab

Open the list with `tab=pending` as a member of staff, and count the rows that it keeps. Shop's seed holds hundreds of orders, so the test searches for each order's number: the pending order's search finds one row, and the shipped order's finds none.

::include[../../../rust/examples/shop/docs/tables/tests/samples/tabs.rs#tables/tabs/5]{meta='title="tests/orders.rs"'}

The list page's `query.tab` prop names the open tab, and `tabCounts` holds each counted tab's count by name once the deferred load arrives. [Test tables](../testing/tables.md) covers the other list requests.

## See also

- How-to: [Keep large tables fast](large-tables.md)
- How-to: [Save and share views](saved-views.md)
- Reference: [QueryFilter](query-filter.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)

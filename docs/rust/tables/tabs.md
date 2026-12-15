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

Give staff a pending queue above the [orders list](index.md). Count the orders waiting for attention and leave the shipped queue without a badge.

## Add the tabs

In `OrderResource`, `Table::tabs` puts **All** first. Each other tab compares `Order::status` with one `OrderStatus` value. `Icon` supplies the tab symbols and `Color` sets the badge colors.

::include[../../../rust/examples/shop/docs/tables/src/tabs.rs#tables/tabs/1]{meta='title="src/admin/resources/orders.rs" preview="Orders 10263, 10264 and 10265 under the tabs All, Pending, Processing and Shipped with their icons, open on All, with a count of 1 on Pending and on Processing."'}

Open `?tab=pending` to combine that queue with the current filters and search. The `tab` key belongs to the tabs alone, so a filter may be named `tab` too, read from `filter[tab]`. Halogen ignores unknown tab names. Names become sentence-case labels unless you pass text or a catalog key to `Tab::label`. On a nullable column, `Tab::filter` with `None` matches nulls.

## Count each tab's records

`Tab::badge_count` shows how many records the tab keeps beside its label, even on an uncounted list. The counts arrive after the rows, all from one query. Each keeps to the resource's scope and to the tab's own conditions, whatever the search and the filters, and leaves out trashed records. Use `badge_color` to change the default gray.

A [count limit](large-tables.md#stop-the-count-early) applies to badges too. A cap of 10,000 reads at most 10,001 matches and shows **10000+** above the cap.

## Keep records by a condition

Import `Is` from `halogen::table` and add this entry to the orders tabs. **To ship** requires a pending or processing order with no shipment time.

::include[../../../rust/examples/shop/docs/tables/src/tabs.rs#tables/tabs/2]

Every constraint and filter must hold. Alongside `Is::OneOf` and `Is::Null` you can use `NotNull`, `Above`, `AtLeast`, `Below` and `AtMost`.

## Keep records through a closure [#keep-records-through-a-method]

For an overdue queue, a condition on the time of the request, `Tab::query_with` gives the tab a closure. The tab checks for a missing shipment time, and the closure keeps the open orders placed more than three days ago.

::include[../../../rust/examples/shop/docs/tables/src/tabs.rs#tables/tabs/3]{meta='title="src/admin/resources/orders.rs"'}

The closure takes a `Builder<Order>` and a `&User` and returns the narrowed builder, after the tab's other constraints. Annotate the query's type, since the tab learns its model from the table only after the closure is written. The user argument serves a personal queue, such as the orders that one member of staff packs.

The panel refuses to boot when the closure's user isn't the panel's user type. A guest's list runs no tab closure, so the tab shows a guest no record.

## Open another tab first

The first tab opens by default. In this `table` function, `Table::default_tab` opens **All** even though **Pending** comes first. An undeclared default fails boot. [Saved views](saved-views.md) keep the selected tab.

::include[../../../rust/examples/shop/docs/tables/src/tabs.rs#tables/tabs/4]{meta='preview="The Pending and All tabs with All selected above orders 10263, 10264 and 10265 and their statuses."'}

## Test a tab

Create one pending order and one shipped order. This test requests `tab=pending` as a staff member and checks both order numbers against the returned list.

::include[../../../rust/examples/shop/docs/tables/tests/samples/tabs.rs#tables/tabs/5]{meta='title="tests/orders.rs"'}

The list page's `query.tab` prop names the open tab. For a counted tab, check its entry by name in `tabCounts` under the same scope. [Test tables](../testing/tables.md) covers list requests.

## See also

- How-to: [Keep large tables fast](large-tables.md)
- How-to: [Save and share views](saved-views.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)

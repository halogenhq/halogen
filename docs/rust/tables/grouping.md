---
title: Group rows
description: Group records by a value, a day or a related record, with optional collapsible headings.
type: how-to
related:
  - tables/sort
  - tables/summaries
  - tables/pagination
  - testing/tables
prerequisites:
  - tables
filament: Group
---

Give staff two ways to scan the [orders list](index.md). They can work through one status at a time or review orders by the day they arrived.

## Offer the groups

In `OrderResource::table`, pass both choices to `Table::groups`. A tuple lets you combine a status and a timestamp. An array works for groups of one value type. Select **Day placed** in **View** to see the latest day first.

::include[../../../rust/examples/shop/src/docs/tables/grouping.rs#tables/grouping/1]{meta='title="src/admin/resources/orders.rs" preview="Orders grouped under the days they were placed, newest first: November 21, November 20 and November 14, 2026, each over its order."'}

The URL records the choice. Open `?group=status` to group by status or `?group=-status` to reverse the order. The list applies its other sorts after the group order. A group that spans pages repeats its heading on each page.

## Group by a column's value

Build a `Group` over `Order::status`. Import `HasOptions` to use `OrderStatus::options()`. Passing those pairs to `labels` sets both the headings and their order. Unmapped values follow the mapped ones. Null values appear under **None**.

Use `label` to name the choice in **View**. Add `collapsible()` so users can close a status group while working on another.

## Group by day

`Group::date` groups `Order::placed_at` under localized day headings. `descending()` starts with the latest day and lets users reverse the order. The query orders by the stored timestamp, so times within a day take priority over the user's sort.

Timestamps follow the request's time zone. Civil dates keep their stored day. A text column fails the date bound.

## Group by a related record

For products, pass `Product::category` and `Category::name` to `Group::relationship`. Each category gets a collapsible group. The name supplies the heading and sort order. The foreign key keeps two categories with identical names in separate groups.

::include[../../../rust/examples/shop/src/docs/tables/grouping.rs#tables/grouping/2]{meta='title="src/admin/resources/products.rs"'}

Use `?group=category__name` to select this grouping. The control takes the relation's name unless you set `label`. Records missing a related record appear last under **None**.

Write both paths in the resource's `table` method so the macro can load the categories and join them for ordering. Rust checks that the title belongs to the related model. A collection fails boot with ``ProductResource can't group by `order_items__quantity`: a table groups by a related record through a `#[belongs_to]` relation, whose foreign key the record holds``.

## Group from the start

This `table` function takes and returns `Table<Order>`. `Table::default_group` adds **Day placed** to the choices and selects it on the first visit. An empty `?group=` clears the default.

::include[../../../rust/examples/shop/src/docs/tables/grouping.rs#tables/grouping/3]{meta='preview="Orders 10265, 10264 and 10263 under the day headings Saturday, November 21, Friday, November 20 and Saturday, November 14, 2026."'}

## Sum up each group

Attach [summaries](summaries.md) to show totals below each value group and in the footer for the page and all matches. Day headings don't have summary rows.

## Limits

Cursor and infinite pagination require non-null group keys ordered by value. An optional relation or label ordering fails boot there. Infinite scrolling joins continued groups under one heading. Browser tables reject grouping.

A user can't choose a group when `visible_for` withholds the table column of the same name. For a heading above several columns, use a [column group](layout.md#head-columns-together).

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)

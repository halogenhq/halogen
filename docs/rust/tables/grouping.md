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

A group puts a list's records under headings. On the [orders list](index.md), staff pack one status at a time, or go through the orders by the day they came in.

## Offer the groups

Pass the groups to `Table::groups` in the resource's `table`, as a tuple when their columns hold different types. Each one is a choice in the list's **View** menu. Here **Day placed** opens with the latest day:

::include[../../../rust/examples/shop/docs/tables/src/grouping.rs#tables/grouping/1]{meta='title="src/admin/resources/orders.rs" preview="Orders grouped under the days they were placed, newest first: November 21, November 20 and November 14, 2026, each over its order."'}

The URL holds the choice: `?group=status` groups by status, and `?group=-status` turns the order of the groups around. The list's sort orders the records inside each group. A group that continues on the next page repeats its heading there.

## Group by a column's value

`Group::new` takes a column, such as `Order::status`, and gives each of its values a heading. Records without a value come under **None**.

`labels` takes pairs of a value and its heading, in the order that the groups follow. `OrderStatus::options()`, from the `HasOptions` trait, gives them for an enum. A value without a label comes after the labelled ones.

`label` names the choice in **View**, which is otherwise the column's name in sentence case. `collapsible()` lets users fold a group's records away.

## Group by day

`Group::date` takes a timestamp, date or date-time column and gives each day a heading in the reader's language. A timestamp falls on its day in the [request's time zone](../../panels/languages.md#time-zones), and a civil date keeps its own. Any other column fails to compile.

`descending()` starts with the latest day, and users can still turn the order around. The query orders by the stored value, so the time of day comes before the list's sort within one day.

## Group by a related record

`Group::relationship` takes a `#[belongs_to]` relation and the related column that titles each group. This products list has a collapsible group for each category:

::include[../../../rust/examples/shop/docs/tables/src/grouping.rs#tables/grouping/2]{meta='title="src/admin/resources/products.rs"'}

The choice is `?group=category__name` in the URL and **Category**, the relation's name, in **View**. The groups follow the category's name, and the product's foreign key tells them apart, so two categories called **Accessories** have a heading each. Products without a category come last, under **None**.

Write both paths in the resource's `table` method, where the macro reads the relation's name. The panel refuses to boot with a relation whose foreign key is on the other table:

```text
ProductResource can't group by `order_items__quantity`: a table groups by a related record through a `#[belongs_to]` relation, whose foreign key the record holds
```

## Group from the start

`Table::default_group` offers its group first and opens the list with it. An empty `?group=` in the URL shows the records without groups.

::include[../../../rust/examples/shop/docs/tables/src/grouping.rs#tables/grouping/3]{meta='preview="Orders 10265, 10264 and 10263 under the day headings Saturday, November 21, Friday, November 20 and Saturday, November 14, 2026."'}

## Sum up each group

A column's [summaries](summaries.md#summaries-of-each-group) add a row of totals under each group, over every matching record and not the page's alone. Under **Day placed**, a count on the order's number tells how many orders came in that day, in the request's time zone.

## Limits

- A table that pages by cursor, `infinite_scroll()` included, groups by a column that is never null and takes no `labels`. The panel checks both at boot.
- A table that [works in the browser](client-side.md) has no groups.

A user is offered no group by a column that `visible_for` withholds from them, and a `?group=` that names it changes nothing. A group by a related record goes when either the foreign key or the related column is withheld. With `Product::category_id` out of sight, the list offers neither the category group nor a [relationship filter](select-filter.md) by category, since both tell which category a product is in.

For a heading over several columns, use a [column group](layout.md#head-columns-together).

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)

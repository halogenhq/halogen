---
title: Group rows
description: Let the team group orders by status or day and products by category, with headings that fold away.
type: how-to
related:
  - tables/summaries
  - tables/saved-views
  - tables/tabs
  - tables/client-side
prerequisites:
  - tables
filament: Group
---

A group puts a list's records under headings. On the [orders list](index.md), staff pack one status at a time, or go through the orders by the day they came in. A [tab](tabs.md) can narrow the list first.

## Offer the groups

Pass the groups to `Groups` in the function that the resource's `Table` takes. Each one is a choice in the list's **View** menu.

::include[../../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/1]{meta='title="admin/orders.go"'}

The URL holds the choice: `?group=status` groups by status, and `?group=-status` turns the order of the groups around. The list's sort orders the records inside each group. A group that continues on the next page repeats its heading there.

## Group by a column's value

`table.NewGroup` takes a pointer to a field of the probe, and gives each of the column's values a heading. Records without a value come under **None**.

`Labels` takes pairs of a value and its heading, built with `table.ValueLabel`, in the order that the groups follow. Shop walks `models.OrderStatuses`, so **Pending** comes first. A value without a label comes after the labelled ones, and a label for a value that the column can't hold fails the boot.

`Label` names the choice in **View**. `Collapsible` lets users fold a group's records away, and `Descending` starts with the last group.

## Group by day

`table.NewDateGroup` takes a `time.Time` or `date.Date` field, and gives each day a heading in the reader's language. An instant falls on its day in the [request's time zone](../../panels/languages.md#time-zones), and a calendar date keeps its own.

`Descending` starts with the latest day, and users can still turn the order around. The query orders by the stored value, so the time of day comes before the list's sort within one day: with **Day placed** descending, the day's last order comes first.

A field of another type fails the boot. `laravel.New` returns the error, here for the order's number:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's date group by number groups a time.Time or a date.Date column, not a string one
```

## Group by a related record

`table.NewRelationshipGroup` takes the field of a `belongs_to` relationship and the database name of the related column that titles each group. This products list has a collapsible group for each category:

::include[../../../go/examples/shop/docs/tables/grouping/admin/products.go#tables/grouping/2]{meta='title="admin/products.go"'}

The choice is `?group=category__name` in the URL. The groups follow the category's name, and the product's foreign key tells them apart, so two categories called **Accessories** have a heading each. Products without a category come last, under **None**.

The panel checks the relationship and its column at boot. A relationship whose foreign key is on the other table, such as a `has_many`, fails the boot with `needs a belongs_to relationship`.

## Group from the start

`DefaultGroup` offers its group first and opens the list with it. An empty `?group=` in the URL shows the records without groups.

::include[../../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/3]{meta='title="admin/orders.go"'}

## Sum up each group

A column's [summaries](summaries.md#summaries-of-each-group) add a row of totals under each group, over every matching record and not the page's alone. A count on the order's number tells how many orders have each status, or under **Day placed**, how many came in that day, in the request's time zone.

## Limits

- A table that pages by cursor, `InfiniteScroll` included, groups by a column of the record that is never null, with no `Labels` and no related record. The panel checks this at boot.
- A table that [works in the browser](client-side.md) has no groups.

A user is offered no group by a column that `VisibleFor` withholds from them, and a `?group=` that names it changes nothing, whether it comes from the address or from a [saved view](saved-views.md). The [search](search.md) leaves a withheld column out too. A group by a related record goes when either the foreign key or the related column is withheld. With the product's `CategoryID` out of sight, the list offers neither the category group nor a [relationship filter](select-filter.md) by category, since both tell which category a product is in.

For a heading over several columns, use a [column group](layout.md#head-columns-together).

## See also

- How-to: [Search a table](search.md)
- How-to: [Save and share views](saved-views.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)

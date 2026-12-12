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

Group the orders by status to see which ones still need packing. Each heading gathers matching rows together. A [tab](tabs.md) can narrow the list first.

## Offer the groups

Pass a table function to the resource's `Table` method. Use `Groups` to put each way of grouping the orders in **View**.

::include[../../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/1]{meta='title="admin/orders.go"'}

The URL records the choice. Open `/admin/orders?group=status` for the status headings or `?group=-status` to reverse their order. The list orders the groups first, then applies the list sort within them. A group that spans pages has a heading on each page.

## Group by a column's value

Pass a pointer to a field of the order probe to `table.NewGroup`. Each distinct value gets a heading. The heading for a null value reads **None**.

`Label` names the choice in **View**. `Labels` takes the headings as `table.ValueLabel` pairs, in the order you want them to appear. Shop uses the sequence in `models.OrderStatuses` so **Pending** comes first. Values without a label follow the labelled ones.

`Collapsible` lets the user hide the rows under a heading. `Descending` starts with the last group first.

## Group by day

`table.NewDateGroup` takes a `time.Time` or `date.Date` field. The panel converts each instant to the [request's time zone](../panels/time-zones.md) before it picks the day. A calendar date already identifies a day. The browser formats that day for the reader.

The query orders by the stored column. With the descending **Day placed** group, later orders on the same day come first.

Passing the order number to the date group stops the panel at boot. The error from `laravel.New` identifies the field and its type.

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's date group by number groups a time.Time or a date.Date column, not a string one
```

## Group by a related record

For products, pass the belongs-to field and the related column's database name to `table.NewRelationshipGroup`. The choice in the URL is `group=category__name`.

::include[../../../go/examples/shop/docs/tables/grouping/admin/products.go#tables/grouping/2]{meta='title="admin/products.go"'}

The panel checks the relationship and the column at boot. It sorts categories by name and uses each product's foreign key to identify the group. Two categories called **Accessories** get separate headings. Products without a category come last under **None**.

## Group from the start

Use `DefaultGroup` to open the orders by day and offer that choice first in **View**. A user can clear the grouping with `?group=` or choose another group.

::include[../../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/3]{meta='title="admin/orders.go"'}

## Sum up each group

Add a [summary](summaries.md#summaries-of-each-group) to a text column. For example, a count on the order number shows how many orders have each status, including matches on other pages. Day headings have no summary row.

## Limits

Use server queries for groups. [Browser tables](client-side.md) reject them at boot. For cursor pagination, choose a non-null value and leave off `Labels` so the cursor can follow the stored order.

The panel removes groups that depend on a column the user can't see. A saved group is subject to the same check when the user applies the view.

## See also

- How-to: [Save and share views](saved-views.md)
- Reference: [QueryBuilder](query-builder.md)
- Reference: [DateFilter](date-filter.md)

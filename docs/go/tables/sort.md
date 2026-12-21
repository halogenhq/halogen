---
title: Sort a table
description: Configure sortable columns, multi-level defaults, named sort functions and the placement of null values.
type: how-to
related:
  - tables/column-basics
  - tables/grouping
  - tables/pagination
  - testing/tables
prerequisites:
  - tables
filament: sortable
---

Open the [orders list](index.md) with recent orders first. Let staff order it by customer, total or order number, and keep their choice in the URL.

## Let users sort by a column

In the orders resource's `Table`, call `Sortable` on each column that staff may order by. `DefaultSort` puts the latest `PlacedAt` first. Sorting the **Customer** column follows the order's customer to its `name`.

::include[../../../go/examples/shop/docs/tables/sort/admin/sorts.go#tables/sort/1]{meta='title="admin/orders.go"'}

Click **Total** for ascending order (`sort=total`) and again for descending (`sort=-total`). On cards, open **View** and choose **Sort by**. The list ignores a name that the table doesn't offer.

A related record's column sorts through a `belongs_to` relationship alone. Among the [relationship aggregates](relationship-columns.md), only `table.NewCountTextColumn` sorts, by its count with no related records as 0. `Sortable` on an existence, sum or average column fails the boot.

## Sort by several columns

Hold `Shift` while you click another header to add a level. `sort=customer__name,-placed_at` orders each customer's purchases by date, within the customer's name. The list takes up to five levels and ignores the rest. Numbers on the headers show each level's place, and the first sorted header announces its direction to assistive technology.

## Set the default order

`DefaultSort` takes one field's pointer and a `table.SortDirection`. `DefaultSortBy` takes several `table.NewSort` levels, as this customers' table does to sort the names alphabetically within each country.

::include[../../../go/examples/shop/docs/tables/sort/admin/sorts.go#tables/sort/2]{meta='title="admin/customers.go"'}

The default applies while the URL asks for no sort that the table accepts. A default level needn't be `Sortable`.

## Sort by an order that no column holds

To show the orders that wait for shipment first, give `DefaultSortBy` a `table.NewNamedSort` level and its `QueryFunc`. The function receives the list's `*model.Builder` and the `table.SortDirection` that the level or the URL asks for, and returns the ordered query.

::include[../../../go/examples/shop/docs/tables/sort/admin/named.go#tables/sort/3]{meta='title="admin/orders.go"'}

In descending order, `waiting_first` puts the orders without a shipment time first, then sorts each set by placement time. `sort=waiting_first` and `sort=-waiting_first` ask for it too. The function runs over the resource's model, which the panel checks at boot. A named sort without `QueryFunc` orders nothing, and fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's default sort, level 1, orders by waiting_first, which has no function: give it one with QueryFunc
```

A computed column sorts through `SortableBy`, which names the stored columns that its header orders by. It says that the column shows those values, as a full name shows a first and a last name. The column then sorts for every user who sees it, even one from whom `VisibleFor` withholds a column that it names, and its order tells that user something of the hidden values. Name only what the column's viewers may know.

## Put empty values first

Nulls fall last in both directions by default, `table.NullsLast`. `SortNulls(table.NullsFirst)` on the shipment time puts the orders that wait for shipment above the shipped ones when staff sort by it.

::include[../../../go/examples/shop/docs/tables/sort/admin/sorts.go#tables/sort/4]{meta='title="admin/orders.go"'}

## Sort codes by their characters

For a product's SKU, `SortCollation(table.CollationBinary)` orders by the characters' codes, upper case first. Without it, PostgreSQL, MySQL and MariaDB order by the database's collation, and SQLite by `NOCASE`, which folds the case of ASCII letters. On a column that isn't text, `SortCollation` fails the boot.

::include[../../../go/examples/shop/docs/tables/sort/admin/sorts.go#tables/sort/5]{meta='title="admin/products.go"'}

## What every sort guarantees

The record's key breaks ties, in the direction of the last level. Equal values keep one order across pages, though a concurrent write can still move a record.

[Cursor pages](pagination.md#page-by-cursor) need sort and group values that the record stores and that are never null. A table that pages by cursor fails the boot with a sortable column that can hold null, a sort by a count, by a related record's column or by a named sort, and with a full-text search, which orders by relevance. A [browser table](client-side.md) compares the loaded column values.

## Index the default order

A large list reads each page in order from an index that holds the whole default order: the columns that every query compares with one value, such as the tenant's, then each level in its direction, then the key. Any part that the index lacks is sorted, over every record that the list matches. The customers above need an index on `country, name, id`.

A level that can be null follows the engine's own order of nulls where it has one, so its index differs by engine. [Databases](../reference/databases.md#sorting) lists them, and [`halogen:doctor`](../deployment/doctor.md#a-large-list-with-no-index-in-its-default-order) names the index that a large list lacks.

## Troubleshooting

### A sort by a column does nothing

Check that the user sees the column and that it calls `Sortable`, or that the sort is a named sort of the default. The list ignores a sort in the URL by any other name, by a column that `VisibleFor` withholds from the user, and every level after the fifth.

### The panel refuses to boot over a sortable relationship column

Check the relation's kind. A related record's column sorts through a `belongs_to` relationship. For a collection, sort by a `table.NewCountTextColumn`, on a list with numbered or simple pages.

## See also

- How-to: [Search a table](search.md)
- How-to: [Paginate and count](pagination.md)
- How-to: [Group rows](grouping.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)

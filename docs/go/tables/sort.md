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

Give order queues a stable default and let users refine it with one or several sortable columns.

Before you start, declare a resource and its table as described in [Tables, queries and filters](index.md).

## Let users sort by a column

Call `Sortable` on each column users may order. A header click selects ascending order and another reverses it. The URL carries `sort=total` or `sort=-total`; **Sort by** inside **View** offers the same choices on cards. Names that no column declares are ignored.

A related column sorts through a `belongs_to` relationship alone. `table.NewCountTextColumn` sorts by its count; the existence, sum and average columns don't sort, and `Sortable` on one of them stops the boot.

::include[../../../go/examples/shop/docs/tables/sort/admin/sorts.go#tables/sort/1]{meta='title="admin/orders.go"'}

## Sort by several columns

Shift-click adds a sort level. The URL joins levels with commas, such as `sort=customer__name,-placed_at`. At most five levels apply. Header numbers indicate priority, and the first sorted header announces the order to assistive technology.

## Set the default order

Use `DefaultSort` for one column, with a pointer to its field and a `table.SortDirection`, or `DefaultSortBy` for an ordered set of `table.NewSort` levels. Defaults apply when the URL contains no accepted sort. Their columns don't need a user-facing `Sortable`.

::include[../../../go/examples/shop/docs/tables/sort/admin/sorts.go#tables/sort/2]{meta='title="admin/customers.go"'}

## Sort by an order that no column holds

Give `DefaultSortBy` a `table.NewNamedSort` level and its `QueryFunc`, which receives the list's `*model.Builder` and the direction and returns the ordered query. The query string asks for it by name, as `?sort=waiting_first` or `?sort=-waiting_first`. The function runs over the resource's model, which the panel checks at boot, and a named sort without one stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's default sort, level 1, orders by waiting_first, which has no function: give it one with QueryFunc
```

A computed column sorts through `SortableBy`, which names the stored columns its header orders by, rather than a function. It says that the column shows those values, as a full name shows a first and a last name, so the column sorts for every user who sees it, even one from whom a column that it names is withheld by `VisibleFor`. Its order then tells that user something of the hidden values: name only what the column's viewers may know.

::include[../../../go/examples/shop/docs/tables/sort/admin/named.go#tables/sort/3]{meta='title="admin/orders.go"'}

## Put empty values first

Set `SortNulls(table.NullsFirst)` to place absent values first. The default, `table.NullsLast`, places them last in either direction across the supported database engines.

::include[../../../go/examples/shop/docs/tables/sort/admin/sorts.go#tables/sort/4]{meta='title="admin/orders.go"'}

## Sort codes by their characters

Use `SortCollation(table.CollationBinary)` for identifiers whose character ordering matters: it orders by code point, upper case first. Otherwise PostgreSQL, MySQL and MariaDB use the database's collation, and SQLite uses `NOCASE`, which folds the case of ASCII letters. `SortCollation` on a column that isn't text stops the boot.

::include[../../../go/examples/shop/docs/tables/sort/admin/sorts.go#tables/sort/5]{meta='title="admin/products.go"'}

## What every sort guarantees

The record key breaks ties in the final level's direction. This keeps equal values in one order across pages, though concurrent writes can move records. Cursor paging requires stored sort and group values that hold no null, and refuses at boot a sort by a count, a related record's column or a named sort. Tables that sort in the browser compare the displayed column values.

## Index the default order

A large list reads each page in order from an index that holds the whole default order: the columns that every query compares with one value, such as the tenant's, then each level in its direction, then the key. Any part that the index lacks is sorted, over every record that the list matches. The customers above need an index on `country, name, id`.

A level that can be null follows the engine's own order of nulls where it has one, so its index differs by engine. [Databases](../reference/databases.md#sorting) lists them, and [`halogen:doctor`](../deployment/doctor.md#a-large-list-with-no-index-in-its-default-order) names the index that a large list lacks.

## Troubleshooting

### A sort by a column does nothing

Check that the user sees the column and that it calls `Sortable`, or that the sort is a named sort of the default. A sort in the URL by any other name, or by a column that `VisibleFor` hides from the user, is ignored, and so is every level after the fifth.

### The panel refuses to boot over a sortable relationship column

Check the relation kind. A related column sorts through a `belongs_to` relationship; for a collection, sort by a `table.NewCountTextColumn`. A table that pages by cursor can't use the count either.

## See also

- How-to: [Paginate and count](pagination.md)
- How-to: [Group rows](grouping.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)

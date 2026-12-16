---
title: Sort a table
description: Configure sortable columns, multi-level defaults, named sorts that order through a closure and the placement of null values.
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

Open the [orders list](index.md) with recent orders first. Let staff change the order by customer, total or order number and keep their choice in the URL.

## Let users sort by a column

In `OrderResource::table`, mark each user choice `sortable()`. `Table::default_sort` puts the latest `placed_at` first. Sorting the **Customer** column follows `Order::customer` to `Customer::name`.

::include[../../../rust/examples/shop/docs/tables/src/sort.rs#tables/sort/1]{meta='title="src/admin/resources/orders.rs" preview="Orders sorted by Placed at, newest first, with a down arrow on its header: #10265 for Hugo Fontaine, #10264 for Poppy Turner and #10263 for Ethan Carter."'}

Click **Total** for ascending order (`sort=total`) and again for descending (`sort=-total`). On cards, open **View** and choose **Sort by**. Halogen ignores names the table doesn't offer.

Sorting by related text requires `#[belongs_to]`. Among [relationship aggregates](relationship-columns.md), only counts support sorting.

## Sort by several columns

Hold `Shift` when clicking another header to add a level. For example, `sort=customer__name,-placed_at` orders each customer's purchases by date within customer name. The list accepts up to five levels. Numbers on the headers show priority. The first sorted header announces its direction to assistive technology.

## Set the default order

Use `Table::default_sort_by` for several levels. This `Table<Customer>` function sorts names alphabetically within each country. Defaults apply when the URL has no accepted sort. You can use a default without making its header sortable.

::include[../../../rust/examples/shop/docs/tables/src/sort.rs#tables/sort/2]{meta='preview="Customers sorted by country and then name, with United Kingdom and Poppy Turner before United States and Ethan Carter."'}

## Sort by an order that no column holds

To show the orders awaiting shipment first, declare a named sort with `Sort::named` and give it its order with `query_with`. The level's direction is a `halogen::table::SortDirection`. The closure receives the `Builder<Order>` and a `laravel::db::Direction`, the one the level or the URL asks for, and returns the ordered builder.

::include[../../../rust/examples/shop/docs/tables/src/sort.rs#tables/sort/3]{meta='title="src/admin/resources/orders.rs"'}

In descending order, `waiting_first` puts null shipment times first, then sorts each set by placement time. `sort=waiting_first` and `sort=-waiting_first` ask for it too. A named sort without `query_with` would order nothing, so the panel refuses to boot.

```text
OrderResource's `waiting_first` sort orders nothing: give `Sort::named("waiting_first", ..)` its order with `query_with`
```

For a computed column backed by stored values, use `sortable_by` to name those columns instead. It says that the column shows those values, as a full name shows a first and a last name, so the column sorts for every user who sees it, even one from whom a column that it names is withheld by `visible_for`. Its order then tells that user something of the hidden values: name only what the column's viewers may know.

## Put empty values first

Nulls fall last in both directions by default. In the orders column tuple, use `Nulls::First` to put orders awaiting shipment above shipped orders when sorting by shipment time.

::include[../../../rust/examples/shop/docs/tables/src/sort.rs#tables/sort/4]{meta='preview="A Shipped at column sorted from its header, the two orders not yet shipped first as dashes, then Nov 15, 2026, 4:05 PM."'}

## Sort codes by their characters

For a product SKU, choose `Collation::Binary` on the sortable column. Otherwise PostgreSQL, MySQL and MariaDB use the database collation. SQLite uses `NOCASE` for ASCII case folding.

::include[../../../rust/examples/shop/docs/tables/src/sort.rs#tables/sort/5]

## What every sort guarantees

The record key breaks ties in the direction of the final level. This keeps equal values in a stable order across pages. Concurrent writes can still move a record.

[Cursor pagination](pagination.md#page-by-cursor) requires non-null stored sort and group values. Counts, named sorts and full-text relevance can't supply that order. [Browser tables](client-side.md) compare loaded column values.

## Index the default order

A large list reads each page in order from an index that holds the whole default order: the columns that every query compares with one value, such as the tenant's, then each level in its direction, then the key. Any part that the index lacks is sorted, over every record that the list matches. The customers above need an index on `country, name, id`.

A level that can be null follows the engine's own order of nulls where it has one, so its index differs by engine. [Databases](../reference/databases.md#sorting) lists them, and [`halogen:doctor`](../deployment/doctor.md#a-large-list-with-no-index-in-its-default-order) names the index that a large list lacks.

## Troubleshooting

### A sort by a column does nothing

Check the column's visibility for that user and the name in the URL. Only an authorized sortable column accepts a user sort. A default alone doesn't enable header sorting.

### The panel refuses to boot over a sortable relationship column

Check the relation type. Use a belongs-to column for related text. For a collection, sort by its count on a list with numbered or simple pages.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)

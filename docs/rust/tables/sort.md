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

Open the [orders list](index.md) with recent orders first. Let staff order it by customer, total or order number, and keep their choice in the URL.

## Let users sort by a column

In `OrderResource::table`, call `sortable()` on each column that staff may order by. `Table::default_sort` puts the latest `placed_at` first. Sorting the **Customer** column follows `Order::customer` to `Customer::name`.

::include[../../../rust/examples/shop/docs/tables/src/sort.rs#tables/sort/1]{meta='title="src/admin/resources/orders.rs" preview="Orders sorted by Placed at, newest first, with a down arrow on its header: #10265 for Hugo Fontaine, #10264 for Poppy Turner and #10263 for Ethan Carter."'}

Click **Total** for ascending order (`sort=total`) and again for descending (`sort=-total`). On cards, open **View** and choose **Sort by**. The list ignores a name that the table doesn't offer.

A related record's column sorts through a `#[belongs_to]` relation alone. Among [relationship aggregates](relationship-columns.md), only a count sorts. Any other sortable relationship column fails the boot.

## Sort by several columns

Hold `Shift` while you click another header to add a level. `sort=customer__name,-placed_at` orders each customer's purchases by date, within the customer's name. The list takes up to five levels and ignores the rest. Numbers on the headers show each level's place, and the first sorted header announces its direction to assistive technology.

## Set the default order

`Table::default_sort_by` takes several levels. This `Table<Customer>` function sorts the names alphabetically within each country.

::include[../../../rust/examples/shop/docs/tables/src/sort.rs#tables/sort/2]{meta='preview="Customers sorted by country and then name, with United Kingdom and Poppy Turner before United States and Ethan Carter."'}

The default applies while the URL asks for no sort that the table accepts. A default level needn't be `sortable()`: the list sorts by it, and the URL may ask for it too.

## Sort by an order that no column holds

To show the orders that wait for shipment first, declare a named sort with `Sort::named` and give it its order with `query_with`. The level's direction is a `halogen::table::SortDirection`. The closure receives the `Builder<Order>` and a `laravel::db::Direction`, the one that the level or the URL asks for, and returns the ordered builder.

::include[../../../rust/examples/shop/docs/tables/src/sort.rs#tables/sort/3]{meta='title="src/admin/resources/orders.rs"'}

In descending order, `waiting_first` puts the orders without a shipment time first, then sorts each set by placement time. `sort=waiting_first` and `sort=-waiting_first` ask for it too. A named sort without `query_with` orders nothing, and fails the boot:

```text
OrderResource's `waiting_first` sort orders nothing: give `Sort::named("waiting_first", ..)` its order with `query_with`
```

A computed column backed by stored values sorts through `sortable_by`, which names those columns. It says that the column shows those values, as a full name shows a first and a last name. The column then sorts for every user who sees it, even one from whom `visible_for` withholds a column that it names, and its order tells that user something of the hidden values. Name only what the column's viewers may know.

## Put empty values first

Nulls fall last in both directions by default. `sort_nulls(Nulls::First)` on the shipment time puts the orders that wait for shipment above the shipped ones when staff sort by it.

::include[../../../rust/examples/shop/docs/tables/src/sort.rs#tables/sort/4]{meta='preview="A Shipped at column sorted from its header, the two orders not yet shipped first as dashes, then Nov 15, 2026, 4:05 PM."'}

## Sort codes by their characters

For a product's SKU, `sort_collation(Collation::Binary)` orders by the characters' codes. Without it, PostgreSQL, MySQL and MariaDB order by the database's collation, and SQLite by `NOCASE`, which folds the case of ASCII letters.

::include[../../../rust/examples/shop/docs/tables/src/sort.rs#tables/sort/5]

## What every sort guarantees

The record's key breaks ties, in the direction of the last level. Equal values keep one order across pages, though a concurrent write can still move a record.

[Cursor pages](pagination.md#page-by-cursor) need sort and group values that the record stores and that are never null. A table that pages by cursor fails the boot with a sortable column that can hold null, a sort by a count, a named sort or a full-text search, which orders by relevance. A [browser table](client-side.md) compares the loaded column values.

## Index the default order

A large list reads each page in order from an index that holds the whole default order: the columns that every query compares with one value, such as the tenant's, then each level in its direction, then the key. Any part that the index lacks is sorted, over every record that the list matches. The customers above need an index on `country, name, id`.

A level that can be null follows the engine's own order of nulls where it has one, so its index differs by engine. [Databases](../reference/databases.md#sorting) lists them, and [`halogen:doctor`](../deployment/doctor.md#a-large-list-with-no-index-in-its-default-order) names the index that a large list lacks.

## Troubleshooting

### A sort by a column does nothing

Check that the user sees the column and that it's `sortable()`, or that the sort is a named sort of the default. The list ignores a sort in the URL by any other name, by a column that `visible_for` withholds from the user, and every level after the fifth.

### The panel refuses to boot over a sortable relationship column

Check the relation. A related record's column sorts through a `#[belongs_to]` relation. For a collection, sort by its count, on a list with numbered or simple pages.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- How-to: [Paginate and count](pagination.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)

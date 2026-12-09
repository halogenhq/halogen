---
title: Sort a table
description: Configure sortable columns, multi-level defaults, custom sort methods and the placement of null values.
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

Let users order records by one column or several, and choose the order for their first visit.

Before you start: define a resource table as described in [Tables](index.md).

## Let users sort by a column

Declare each user-sortable column with `sortable()`:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Orders sorted by Placed at, newest first, with a down arrow on its header: #10265 for Hugo Fontaine, #10264 for Poppy Turner and #10263 for Ethan Carter."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number).prefix("#").sortable(),
                TextColumn::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .sortable(),
                TextColumn::new(Order::total).money("USD").sortable(),
                TextColumn::new(Order::placed_at).date_time().sortable(),
            ))
            .default_sort(Order::placed_at, SortDirection::Desc)
    }
}
# fn main() {}
```

A header click sorts ascending; another reverses the direction. The URL records this as `sort=total` or `sort=-total`. **Sort by**, inside **View**, offers the same choices on cards and phones. The server ignores names the table doesn't allow.

A relationship column sorts through a `#[belongs_to]` relation; other relation types fail the boot check. Counts support sorting, while `exists`, `sum` and `avg` do not. [Relationship and aggregate columns](relationship-columns.md) covers those constructors.

## Sort by several columns

Shift-click a header to add a level. For example, `sort=customer__name,-placed_at` orders customers alphabetically, then their orders by most recent placement. The limit is five levels (`MAX_SORT_LEVELS`).

Headers display their level numbers. The first sorted header announces the ordering to screen readers, and **Sort by** lists the active levels.

## Set the default order

Use `default_sort` for one column or `default_sort_by` for multiple levels. The defaults apply when the URL supplies no accepted sort. Their columns need not declare `sortable()`:

```rust,standalone_crate {preview="Customers sorted by country and then name, with United Kingdom and Poppy Turner before United States and Ethan Carter."}
# use app::*;
use halogen::table::{Sort, Table, TextColumn};
use crate::models::*;

fn table(table: Table<Customer>) -> Table<Customer> {
    table
        .columns((
            TextColumn::new(Customer::country),
            TextColumn::new(Customer::name),
        ))
        .default_sort_by([Sort::asc(Customer::country), Sort::asc(Customer::name)])
}
# fn main() {}
```

## Sort by an order that no column holds

Name a resource method with `Sort::using` and mark it with `#[sort]`. It receives the query and direction:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Sort, SortDirection, Table, TextColumn};
use laravel::db::{Builder, Direction, expr};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number).sortable(),
                TextColumn::new(Order::placed_at).date_time().sortable(),
            ))
            .default_sort_by([Sort::using("waiting_first", SortDirection::Desc)])
    }

    /// The orders still to ship, then the shipped ones, newest first when descending.
    #[sort("waiting_first")]
    fn waiting_first(query: Builder<Order>, direction: Direction) -> Builder<Order> {
        query
            .order_by(expr(Order::shipped_at.is_null()).order(direction))
            .order_by(Order::placed_at.expr().order(direction))
    }
}
# fn main() {}
```

Request this ordering with `sort=-waiting_first`. Each named sort must have a matching method, and each marked method must have a declaration. A mismatch fails at boot.

Computed columns use `sortable_by` to name their underlying model columns. See [Relationship and aggregate columns](relationship-columns.md#textcolumncomputed).

## Put empty values first

Nulls sort last in either direction on every supported database. Use `sort_nulls(Nulls::First)` to place missing values first:

```rust,standalone_crate {preview="A Shipped at column sorted from its header, the two orders not yet shipped first as dashes, then Nov 15, 2026, 4:05 PM."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::shipped_at)
    .date_time()
    .sortable()
    .sort_nulls(Nulls::First)
# ,)) }
# fn main() {}
```

## Sort codes by their characters

Text sorting follows the database collation on PostgreSQL, MySQL and MariaDB. SQLite uses `NOCASE` for ASCII case folding. Use `Collation::Binary` for character ordering of codes or paths:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Product>) -> Table<Product> { table.columns((
TextColumn::new(Product::sku)
    .sortable()
    .sort_collation(Collation::Binary)
# ,)) }
# fn main() {}
```

## What every sort guarantees

The record key breaks ties in the final level's direction, giving equal sort values a stable order across pages. Concurrent writes can still move records between pages.

Cursor pagination requires non-null stored sort values. Counts, custom sort methods and full-text relevance cannot supply a cursor sort; incompatible declarations fail at boot. Cursor text ordering follows the database collation. See [Paginate and count](pagination.md#page-by-cursor).

A [client-side table](client-side.md#sort-and-search-in-the-browser) sorts the column values sent to the browser.

## Troubleshooting

### A sort by a column does nothing

Check that the requesting user can see the column and that it is sortable or included in the default sort. Other sort parameters are ignored.

### The panel refuses to boot over a sortable relationship column

Use a `#[belongs_to]` relation. For a collection, choose a sortable `TextColumn::count`, or display an aggregate without sorting it.

## See also

- Reference: [Column basics](column-basics.md#sortable)
- Guide: [Group rows](grouping.md)
- Guide: [Paginate and count](pagination.md)
- Testing: [Test tables](../testing/tables.md)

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

Let the team order a list by one column or several, with a default order for its first visit.

Before you start: declare a resource table as described in [Tables](index.md).

## Let users sort by a column

Add `sortable()` to each column users may sort:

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

Clicking a header sorts ascending; clicking again reverses it. The URL uses `sort=total` or `sort=-total`. **Sort by**, in **View**, provides the same choices on cards and phones. The server ignores sort names the table doesn't allow.

A relationship column can sort through a `#[belongs_to]` relation. Other relation types fail the boot check. Counts can sort; `exists`, `sum` and `avg` cannot. See [Relationship and aggregate columns](relationship-columns.md).

## Sort by several columns

Shift-click a header to add a sort level. For example, `sort=customer__name,-placed_at` orders customers alphabetically, then each customer's orders by most recent placement. The server accepts up to five levels (`MAX_SORT_LEVELS`). Headers show their level numbers, and the first sorted header announces the ordering to screen readers. **Sort by** also displays the active multi-level order.

## Set the default order

Use `default_sort` for one column or `default_sort_by` for several. Defaults apply when the URL supplies no accepted sort. A default column can sort even without `sortable()`:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> {
table.default_sort_by([Sort::asc(Customer::country), Sort::asc(Customer::name)])
# }
# fn main() {}
```

## Sort by an order that no column holds

Use `Sort::using` to name a resource method marked `#[sort]`. The method receives the query and direction:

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

The URL can request this order with `sort=-waiting_first`. Every named sort needs a matching method, and every marked method needs a declared sort; mismatches fail at boot.

For a computed value, `sortable_by` names the underlying model columns instead. See [Relationship and aggregate columns](relationship-columns.md#textcolumncomputed).

## Put empty values first

Null values sort last in either direction on every supported database. Set `sort_nulls(Nulls::First)` to put them first:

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

Text uses the database's collation on PostgreSQL, MySQL and MariaDB. SQLite uses `NOCASE`, which folds ASCII case. Choose `Collation::Binary` for character ordering of codes or paths:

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

The record key breaks ties, in the last level's direction. Equal sort values therefore have a stable order across pages. Concurrent inserts, updates or deletes can still change which records occupy a page.

Cursor pagination requires non-null stored sort values. Counts, custom sort methods and full-text relevance cannot form a cursor sort; incompatible declarations fail at boot. Cursor text ordering follows the database collation. See [Paginate and count](pagination.md#page-by-cursor).

A [client-side table](client-side.md#sort-and-search-in-the-browser) sorts only by the values sent for its columns.

## Troubleshooting

### A sort by a column does nothing

Check that the column is sortable or part of the default sort, and visible to the requesting user. Other sort parameters are ignored.

### The panel refuses to boot over a sortable relationship column

Relationship sorting requires `#[belongs_to]`. For a collection relation, use a sortable `TextColumn::count`, or display an aggregate without making it sortable.

## See also

- Reference: [Column basics](column-basics.md#sortable)
- Guide: [Group rows](grouping.md)
- Guide: [Paginate and count](pagination.md)
- Testing: [Test tables](../testing/tables.md)

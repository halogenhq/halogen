---
title: Sort a table
description: Let users sort a list by its columns over several levels, set the default order, and sort by an order that no column holds.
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

Let the team sort the orders by any figure they read, keep the newest first until they choose, and order records in ways that no single column holds.

Before you start: a resource with a table, as in [Tables](index.md).

## Let users sort by a column

`sortable()` on a column lets users sort by it. A click on its header sorts the list, which the URL records as `sort=total`, or `sort=-total` from the highest down, and another click reverses it:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

The **Sort by** select in the list's **View** menu sorts by any sortable column in either direction, and stands in for the headers on a phone, where every record is a card. The server keeps only the sorts that the table allows and ignores any other `sort`.

A relationship column sorts only through a `#[belongs_to]` relation, whose foreign key the record holds, as `Order::customer`; a sortable relationship column through any other relation stops the panel's boot. `TextColumn::count` sorts too. `exists`, `sum` and `avg` don't (see [Relationship and aggregate columns](relationship-columns.md)).

## Sort by several columns

A shift-click on a header adds the column as the sort's next level: `sort=customer__name,-placed_at` sorts by customer, and each customer's orders newest first. A list sorts by up to five levels (`MAX_SORT_LEVELS`). With several levels, each sorted header shows its level's number, and the first one tells screen readers how the list is sorted. The **Sort by** select offers the sort of several levels as a choice of its own.

## Set the default order

`default_sort` sorts the list while its URL asks for no sort, and shows the arrow in that column's header. The list may then sort by that column even when it isn't `sortable()`. `default_sort_by` sets a default of several levels:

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

Some orders are in no column, such as the orders still waiting to ship before the shipped ones. `Sort::using("name", direction)` sorts through the resource's method marked `#[sort("name")]`, which receives the query and the direction and adds orders of its own:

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

The URL can name the method as a level, as `sort=-waiting_first`. The panel refuses to boot when a sort names a method that the resource doesn't mark, or the resource marks one that no sort names.

A computed column has no database column to sort by, so `sortable_by([..])` names the model columns that sort it, one after another. [Relationship and aggregate columns](relationship-columns.md#textcolumncomputed) shows it.

## Put empty values first

Every column that a sort uses follows the same rule on every database: records without a value come last, ascending and descending alike. A sort by **Shipped at** lists the shipped orders first in both directions. `sort_nulls(Nulls::First)` puts the empty ones first instead:

```rust,standalone_crate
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

Text sorts alphabetically, capitals and small letters together: PostgreSQL, MySQL and MariaDB use the database's collation, which follows the language on a UTF-8 database, and SQLite uses `NOCASE`, which folds ASCII letters alone. `sort_collation(Collation::Binary)` sorts a text column by code point instead, capitals first, as codes and paths want:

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

Every sort ends with the record's key, in the direction of its last level, so records that every level ranks equal keep one order from page to page and never repeat or go missing between pages.

A table that pages by cursor compares the sorted columns' stored values from one page to the next. It sorts only by columns that never hold `NULL`, never by a count, a `Sort::using` method or a full-text search's relevance, and its text follows the database's own collation. Any other sort stops the panel's boot with an error that names the column. [Paginate and count](pagination.md#page-by-cursor) has the details.

A [client-side table](client-side.md#sort-and-search-in-the-browser) sorts in the browser, and accepts only sorts by a column's own value.

## Troubleshooting

### A sort by a column does nothing

The column isn't `sortable()`, isn't the default sort's column, or `visible_when` hides it from the user. The server ignores a `sort` that the table doesn't allow.

### The panel refuses to boot over a sortable relationship column

Only a `#[belongs_to]` relation sorts, since the record holds its foreign key. Show a `has_many` relation's figure with `TextColumn::count` or `sum` instead.

## See also

- Reference: [Column basics](column-basics.md#sortable)
- Guide: [Group rows](grouping.md)
- Guide: [Paginate and count](pagination.md)
- Testing: [Test tables](../testing/tables.md)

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

Give order queues a stable default and let users refine it with one or several sortable columns.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Let users sort by a column

Call `sortable()` on each column users may order. A header click selects ascending order and another reverses it. The URL carries `sort=total` or `sort=-total`; **Sort by** inside **View** offers the same choices on cards. Undeclared names are ignored.

Relationship sorting requires `#[belongs_to]`. Counts support sorting; existence, sum and average aggregates do not.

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

## Sort by several columns

Shift-click adds a sort level. The URL joins levels with commas, such as `sort=customer__name,-placed_at`. At most five levels apply. Header numbers indicate priority, and the first sorted header announces the order to assistive technology.

## Set the default order

Use `default_sort` for one column or `default_sort_by` for an ordered set of levels. Defaults apply when the URL contains no accepted sort. Their columns do not need a user-facing `sortable()` declaration.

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

Declare `Sort::named` and pair it with a resource method marked `#[sort]`. The method receives the query and direction and returns the ordered query. A declaration without its matching method, or the reverse, fails boot.

Computed columns use `sortable_by` to name stored columns instead of a custom method.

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
            .default_sort_by([Sort::named("waiting_first", SortDirection::Desc)])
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

## Put empty values first

Set `sort_nulls(Nulls::First)` to place absent values first. The default places them last for either direction across the supported database engines.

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

Use `Collation::Binary` for identifiers whose character ordering matters. Otherwise PostgreSQL, MySQL and MariaDB use database collation; SQLite uses `NOCASE` for ASCII case folding.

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

The record key breaks ties in the final level’s direction. This keeps equal values in one order across pages, though concurrent writes can move records. Cursor ordering requires non-null stored sort and group values and rejects counts, named methods and full-text relevance. Browser tables compare the displayed column values.

## Troubleshooting

### A sort by a column does nothing

Check that the user receives the column and that its sort is declared or accepted as a default. Unrecognized or unauthorized URL sorts are ignored.

### The panel refuses to boot over a sortable relationship column

Check the relation kind. Use a belongs-to relation for related text sorting, or a count for a collection. Cursor tables cannot use the count alternative.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)

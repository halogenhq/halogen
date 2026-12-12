---
title: Group rows
description: Group records by a value, a day or a related record, with optional collapsible headings.
type: how-to
related:
  - tables/sort
  - tables/summaries
  - tables/pagination
  - testing/tables
prerequisites:
  - tables
filament: Group
---

Keep related order rows together under labelled, optionally collapsible group headings.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Offer the groups

Pass typed `Group` declarations to `groups`. Users choose an offered group through **View**. The URL stores `group=status`, for example; a leading minus reverses group order. Within each group the list’s sort still applies. Pass a tuple to mix group value types or an array for one type. A group spanning pages has a heading on each page containing its rows.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Orders grouped under the days they were placed, newest first: November 21, November 20 and November 14, 2026, each over its order."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Group, Table, TextColumn};
use halogen::HasOptions;

use crate::models::{Order, OrderPolicy, OrderStatus};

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
                TextColumn::new(Order::number),
                TextColumn::new(Order::placed_at).date_time().sortable(),
            ))
            .groups((
                Group::new(Order::status)
                    .labels(OrderStatus::options())
                    .collapsible(),
                Group::date(Order::placed_at).label("Day placed").descending(),
            ))
    }
}
# fn main() {}
```

## Group by a column's value

Construct `Group::new` over a stored column. Null values use **None**. `label` names the grouping; `labels` maps typed values to headings and selects their order, with unmapped values following them. `collapsible()` adds an expand control, and `descending()` selects an initial descending order that users can reverse.

## Group by day

Use `Group::date` over a date-capable column. Timestamp day boundaries follow the request’s time zone; civil values retain their stored interpretation. Headings are localized dates. The records of one day follow each other by their stored time, ahead of the user’s sort, since the query orders by the column itself. A text column fails the date-type bound.

## Group by a related record

Pass a `#[belongs_to]` relation and a column of its related model to `Group::relationship`. Each related record is a group, titled by that column and ordered by it, and the records without a related record form the last group, under **None**. Two related records with the same title stay two groups, since the group's key is the foreign key. The grouping is named after the relation unless `label` names it, and the URL names it as its relationship column does, `group=category__name`.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Group, Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((
                TextColumn::new(Product::name).sortable(),
                TextColumn::new(Product::price).money("USD"),
            ))
            .groups((Group::relationship(Product::category, Category::name).collapsible(),))
    }
}
# fn main() {}
```

Write the relation and the column as paths in `table()`: the resource macro reads them to load the related records with each page and to join the related table for the order. The compiler refuses a column of another model than the related one. A relation of another kind, such as a has-many, fails boot with ``ProductResource can't group by `order_items__quantity`: a table groups by a related record through a `#[belongs_to]` relation, whose foreign key the record holds``.

## Group from the start

Pass a `Group` to `default_group` to select it initially. An explicit empty `group` URL value clears the default. A descending declaration reverses group order. The default also becomes an offered group.

```rust,standalone_crate {preview="Orders 10265, 10264 and 10263 under the day headings Saturday, November 21, Friday, November 20 and Saturday, November 14, 2026."}
# use app::*;
use halogen::table::{Group, Table, TextColumn};
use crate::models::*;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((
            TextColumn::new(Order::number),
            TextColumn::new(Order::placed_at).date_time(),
        ))
        .default_group(
            Group::date(Order::placed_at).label("Day placed").descending(),
        )
}
# fn main() {}
```

## Sum up each group

Attach column summarizers to show group totals alongside page and matching-record scopes. [Summarize columns](summaries.md) covers the scope labels and visibility rules.

## Limits

Cursor and infinite pagination require non-null group columns ordered by value, so a group by an optional relation fails boot under them, and label-based group ordering fails boot. Infinite scrolling joins continued groups beneath one heading. Browser tables reject grouping. A user isn't offered a group whose table column of the same name `visible_for` hides from them. For a shared heading above columns rather than rows, use a [column group](layout.md#head-columns-together).

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)

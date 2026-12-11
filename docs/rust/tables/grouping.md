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
roadmap: [P49]
---

Group orders by status or placement day so the team can read related records under a shared heading.

Before you start: define a resource table as described in [Tables](index.md).

## Offer the groups

Use `Table::groups` to supply the choices in **Group by**, inside **View**:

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

Pass a tuple to mix column types, or an array for groups of one type. A selection appears in the URL as `group=status`; `group=-status` requests descending order. The server accepts only declared groups, orders by the group first, then applies the list's sort within it.

Each page carries its group boundaries. A group that spans numbered pages has a heading on every page containing its records.

## Group by a column's value

`Group::new` gathers equal values under a heading. Null values appear under **None**. Its options control the headings and the chooser:

- `labels(OrderStatus::options())` supplies labels and group order. Values absent from the options follow them.
- `label("Status")` names the choice in **Group by**.
- `collapsible()` adds a control to hide and reveal each group's records.
- `descending()` selects descending order initially; users can choose either direction.

## Group by day

`Group::date(Order::placed_at)` gathers records by the day of a date, timestamp or date-time column. Timestamp boundaries follow the request's [time zone](../panels/time-zones.md). Headings use localized dates. Within a day, the column's time takes precedence over the user's sort.

A non-date column fails to compile with "a date component can't show a column of type `String`".

## Group by a related record

To group products by category, pass a `#[belongs_to]` relation and its title column:

```rust,ignore
table.groups([Group::relationship(Product::category, Category::name).collapsible()])
```

## Group from the start

Use `default_group` to group visits whose URL has no group parameter. Include the order number and placement time so each heading has records to identify:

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

The default also becomes an offered group. Choosing **Not grouped** sends `group=` and overrides it.

## Sum up each group

Grouped tables can show summaries after each group, alongside page and matching-record summaries. [Summarize columns](summaries.md#summarize-each-group) describes their declarations.

## Limits

Cursor pagination and [infinite scroll](pagination.md#scroll-without-a-pager) require non-null group columns ordered by value. Label-based ordering fails the boot check. Infinite scrolling joins a group continued across pages beneath one heading.

A [client-side table](custom-data.md#sort-and-search-in-the-browser) cannot declare groups. Group headings appear above cards on phones.

For headings across columns rather than rows, use a [column group](layout.md#head-columns-together).

## See also

- Guide: [Sort a table](sort.md)
- Guide: [Summarize columns](summaries.md)
- Concept: [Tables](index.md)
- Testing: [Test tables](../testing/tables.md)

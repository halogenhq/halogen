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

Arrange orders by status or placement day, with a heading above each group and an optional control to collapse its records.

Before you start: declare a resource table as described in [Tables](index.md).

## Offer the groups

Declare the choices for **Group by** in **View** with `groups`:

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

Use a tuple for mixed column types, or an array for one type. The URL identifies the choice as `group=status` or `group=-status`. The server accepts declared groups and orders by the group before applying the list's sort within it.

Group boundaries travel with each page. When a group spans numbered pages, its heading appears on each page that contains its records.

## Group by a column's value

`Group::new` groups equal values together. The heading shows the value, or **None** for null. Configure it with:

- `labels(OrderStatus::options())` to label and order groups by the supplied options. Unlabelled values follow them.
- `label("Status")` to name the choice in **Group by**.
- `collapsible()` to let users hide and reveal a group's records.
- `descending()` to select descending order initially. Both directions remain available.

## Group by day

`Group::date(Order::placed_at)` groups a date, timestamp or date-time column by day. Timestamp days follow the request's [time zone](../panels/time-zones.md). Headings show localized dates, and records within a day follow the column's time before the user's sort. A non-date column fails to compile with "a date component can't show a column of type `String`".

## Group by a related record

Use a `#[belongs_to]` relation and its title column to group products by category:

```rust,ignore
table.groups([Group::relationship(Product::category, Category::name).collapsible()])
```

## Group from the start

Set `default_group` for visits without a group parameter. Choosing **Not grouped** sends `group=` and overrides that default:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> {
table.default_group(Group::date(Order::placed_at).label("Day placed").descending())
# }
# fn main() {}
```

## Sum up each group

A grouped table can display summaries beneath each group's records, as well as page and matching-record summaries. See [Summarize columns](summaries.md#summarize-each-group).

## Limits

Cursor pagination, including [infinite scroll](pagination.md#scroll-without-a-pager), requires non-null group columns and value ordering. Label-based group ordering fails the boot check. Infinite scrolling combines a group continued across pages under one heading.

A [client-side table](client-side.md#sort-and-search-in-the-browser) cannot declare groups. On phones, group headings appear above their cards.

To group column headers instead of records, use a [column group](layout.md#head-columns-together).

## See also

- Guide: [Sort a table](sort.md)
- Guide: [Summarize columns](summaries.md)
- Concept: [Tables](index.md)
- Testing: [Test tables](../testing/tables.md)

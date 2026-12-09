---
title: Group rows
description: Let users group a list's records by a column's value, a day or a related record, under rows that collapse, with the group kept in the URL.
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

Let the team see the orders by status, or day by day, each group under a row that names it and folds away once it's done.

Before you start: a resource with a table, as in [Tables](index.md).

## Offer the groups

`groups` lists the groups a user may pick from the **Group by** select of the list's **View** menu. A grouped list shows each group's records together under a row that names the group, and the URL records it, as `group=status`, or `group=-status` from the highest value down:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

`groups` takes an array of groups over one column type, or a tuple to mix them, as here. The server orders the records by the group first and by the sort after it, so the user's sort orders the records within each group. It takes `group` only when it names one of the table's groups.

Each page carries where its groups start and end, read with its records. A group that goes on past the end of a page goes on under its row again at the top of the next.

## Group by a column's value

`Group::new(Order::status)` groups by the column's value, titles each group by its value, and puts the records without a value under **None**. Its options:

- `labels(OrderStatus::options())` titles each group by its value's label, and orders the groups in the labels' order rather than by value, so the statuses follow an order's way from **Pending** to **Delivered**. Values without a label come after them.
- `label("Status")` names the group in the **Group by** select, which otherwise names it after its column.
- `collapsible()` makes each group's row a button that hides its records and shows them again.
- `descending()` starts the groups from the highest value down when the user picks the group. The select offers every group in both orders.

## Group by day

`Group::date(Order::placed_at)` groups a timestamp, date or date-time column by its day in the [panel's time zone](../panels/time-zones.md), and each group's row writes the day out in full in the viewer's locale. The records of one day follow each other by the column's time, whatever the user's sort. `Group::date` compiles only on a date column; on another it fails with "a date component can't show a column of type `String`".

## Group by a related record

`Group::relationship(Product::category, Category::name)` groups the products by their category, titled by the category's name, through a `#[belongs_to]` relation:

```rust,ignore
table.groups([Group::relationship(Product::category, Category::name).collapsible()])
```

## Group from the start

`default_group` groups the list while the URL names no group. An empty `group=`, which the select's **Not grouped** sends, lists the records ungrouped:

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

Each column's summaries show for each group under its records, as well as for the page and every matching record, so a day's group of orders closes with its revenue. [Summarize columns](summaries.md#summarize-each-group) shows them.

## Limits

- A table that pages by cursor, [infinite scroll](pagination.md#scroll-without-a-pager) included, orders by columns alone, the group's column first, and its cursor can't hold `NULL`. It groups only by a column that never holds `NULL`, titled by its value rather than by `labels`, and the panel refuses to boot with any other group, naming its column. A list that scrolls infinitely shows a group that runs from one page into the next under a single row.
- A [client-side table](client-side.md#sort-and-search-in-the-browser) doesn't group, and the panel refuses to boot when one declares groups.
- On a phone, each group's cards follow the group's title.

Grouping arranges records. A [column group](layout.md#head-columns-together) arranges headers, which is a different feature.

## See also

- Guide: [Sort a table](sort.md)
- Guide: [Summarize columns](summaries.md)
- Concept: [Tables](index.md)
- Testing: [Test tables](../testing/tables.md)

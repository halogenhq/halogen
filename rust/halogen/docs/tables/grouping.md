# Grouping

Put records with the same value, day or related record together under a heading.

## Introduction

Grouping puts records with the same value together under a heading. You may offer your team one or more ways to group a [table](index.md) using `groups`. Pass the column to `Group::new`:

```rs title="src/admin/resources/orders.rs" preview="Orders under the headings France, United Kingdom and United States, one order in each."
use halogen::form::{Form, TextInput};
use halogen::table::{Group, Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .groups((
                Group::new(Order::status),
                Group::new(Order::shipping_country),
            ))
    }
}
```

Your team chooses a group under **Display**, in the **Group by** select. The table isn't grouped until they do.

The groups come in order, and your [sorting](sorting-and-pagination.md) then applies inside each one. If a group doesn't fit on one page, it continues on the next.

## Grouping by default

To open the table with a group already chosen, use `default_group`:

```rs title="src/admin/resources/orders.rs" preview="Orders grouped by country, with the Display panel open and Group by set to Shipping country, ascending."
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total).money("USD"),
    ))
    .default_group(Group::new(Order::shipping_country))
```

You don't need to list this group again. It comes first in the select, before the others.

Your team may still choose **Not grouped**. A link does the same with an empty group, as in `/admin/orders?group=`.

## Naming a group

By default, Halogen names a group after its column or its relationship. You may choose another name for the select using `label`:

```rs title="src/admin/resources/orders.rs" preview="Orders grouped by country, with the Display panel open and Group by set to Destination."
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total).money("USD"),
    ))
    .groups([Group::new(Order::shipping_country).label("Destination")])
```

### Naming each group

By default, each heading shows the value from the database. You may write your own headings using `labels`:

```rs title="src/admin/resources/orders.rs" preview="Orders under the headings Being packed, Waiting for payment and With the carrier."
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total).money("USD"),
    ))
    .groups([Group::new(Order::status).labels([
        (OrderStatus::Processing, "Being packed"),
        (OrderStatus::Pending, "Waiting for payment"),
        (OrderStatus::Shipped, "With the carrier"),
    ])])
```

If the column holds an [enum](../resources/enums.md), pass its labels, as in `.labels(OrderStatus::options())`.

The groups follow the order of your list. Any value that isn't on the list comes last, under its own name.

## Grouping by day

If you group by a date and time, almost every record gets its own group. To put a whole day together, use `Group::date`:

```rs title="src/admin/resources/orders.rs" preview="Orders under the headings Saturday, November 21, Friday, November 20 and Saturday, November 14, 2026."
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total).money("USD"),
    ))
    .groups([Group::date(Order::placed_at)
        .label("Day placed")
        .descending()])
```

Days start and end in the user's time zone. In this example, `descending` puts the latest day first. Your team may reverse the order under **Display**.

## Grouping by a related record

You may group products by their category. Pass the belongs-to relationship and the field to use as the heading to `Group::relationship`:

```rs title="src/admin/resources/products.rs" preview="Products under the headings Headphones, Kitchen and Lighting."
table
    .columns((
        TextColumn::new(Product::name),
        TextColumn::new(Product::price).money("USD"),
    ))
    .groups([Group::relationship(Product::category, Category::name)])
```

Two categories with the same name stay apart, because Halogen groups by the record and not by its name. Products without a category come last.

## Folding a group

To let your team close the groups they don't need, use `collapsible`. Clicking a heading then hides its records:

```rs title="src/admin/resources/orders.rs" preview="Orders grouped by country, with the United Kingdom group closed."
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total).money("USD"),
    ))
    .groups([Group::new(Order::shipping_country).collapsible()])
```

A long list may be easier to read with every group closed. To open the list on its headings alone, use `collapsed`. Your team then opens the groups they need:

```rs title="src/admin/resources/orders.rs" preview="Orders grouped by country, with every group closed but the United Kingdom."
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total).money("USD"),
    ))
    .default_group(Group::new(Order::shipping_country).collapsed())
```

You don't need `collapsible` beside it.

## Adding totals to a group

If your columns have [summaries](summaries.md), each group shows its own. For example, you may see the units in stock for each category.

If only one column has a summary, it's in the group's heading. With more, an open group ends with a row of its own, and a closed one shows them all in its heading.

## Available methods

| Option | Method | Does |
|---|---|---|
| Choices | `groups` | Offer one or more groups. |
| Default | `default_group` | Open the table with a group chosen. |
| Value | `Group::new` | Group by the value of a column. |
| Day | `Group::date` | Group a date and time by its day. |
| Related record | `Group::relationship` | Group by a related record. |
| Name | `label` | Change the group's name in the select. |
| Headings | `labels` | Write the headings and set their order. |
| Order | `descending` | Start from the highest value. |
| Folding | `collapsible`, `collapsed` | Let your team close a group, or start with every group closed. |

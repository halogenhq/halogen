# Enums

Give each value of an enum a label, a color, an icon and a description, and show them across the panel.

## Introduction

Many columns hold one of a few values, such as the status of an order. If you write those values as an enum, each one may bring its own label, color and icon. You choose them once, and your forms, tables and charts show them alike:

```rs title="src/models/order.rs"
use halogen::{HasColor, HasIcon, HasLabel, HasOptions};
use serde::{Deserialize, Serialize};

#[derive(
    Clone,
    Copy,
    Serialize,
    Deserialize,
    laravel::Enum,
    HasLabel,
    HasColor,
    HasIcon,
    HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    #[color(Warning)]
    #[icon(Clock)]
    Pending,
    #[color(Info)]
    #[icon(Package)]
    Processing,
    #[color(Primary)]
    #[icon(Truck)]
    Shipped,
    #[color(Success)]
    #[icon(PackageCheck)]
    Delivered,
    #[color(Danger)]
    #[icon(CircleX)]
    Cancelled,
}
```

Each trait has a derive of its own, and you only need the ones that you use. `HasOptions` lists the variants in the order you declare them, and it needs `HasLabel`. The derives take an enum whose variants hold no data.

A list may then show the status in a badge:

```rs title="src/admin/resources/orders.rs" preview="A Status column of badges with the statuses’ labels and colors: Shipped in the primary color, Processing in blue and Pending in amber."
use halogen::table::*;

use crate::models::*;

pub fn table(table: Table<Order>) -> Table<Order> {
    table.columns([TextColumn::new(Order::status)
        .badge()
        .enum_labels()
        .enum_colors()])
}
```

## Writing the labels

`HasLabel` makes each label from the name of the variant, so `InReview` reads "In review". For other words, write them in `#[label]`:

```rs title="src/models/customer.rs"
/// A way the shop may contact a customer about their orders, which the customer agreed
/// to.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    halogen::HasLabel,
    halogen::HasIcon,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum ContactChannel {
    #[icon(Mail)]
    Email,
    #[label("SMS")]
    #[icon(MessageSquare)]
    Sms,
    #[icon(Phone)]
    Phone,
}
```

The label is only what people read. The database, the form and the address of a filtered list hold the value, such as `sms`, so you may change a label at any time.

If your panel has several languages, write the labels in English and put their translations in your [language files](../panels/languages.md#translating-your-own-texts).

## Choosing the colors

`HasColor` reads the `#[color]` of each variant, which every variant needs. It takes the name of a `halogen::Color`, such as `Success`.

A badge, a toggle button and the heading of a [board](../tables/board.md) show the color:

```rs title="src/admin/resources/orders.rs" preview="Five columns with a colored dot before each heading, from amber for Pending to red for Cancelled."
use halogen::HasColor;

table.board(Board::new(Order::status).colors(OrderStatus::colors()))
```

Choose a color for what it means, such as red for a cancelled order. The [appearance page](../panels/appearance.md#colors) says what each of them is for.

## Choosing the icons

`HasIcon` reads the `#[icon]` of each variant, which every variant needs. It takes the name of a `halogen::Icon`, such as `Truck`.

Here, the page of a customer shows how they may be contacted:

```rs title="src/admin/resources/customers.rs" preview="A mail icon beside Email and a speech bubble beside SMS."
IconEntry::new(Customer::contact_channels)
    .enum_icons()
    .enum_labels()
    .wrap(),
```

## Adding descriptions

If a label isn't enough, a [select](../forms/select.md#adding-descriptions), a [radio](../forms/radio.md#adding-descriptions) and a [checkbox list](../forms/checkbox-list.md) may show a line of text under each option. Derive `HasDescription`, and write the text in `#[description]`:

```rs title="src/models/customer.rs"
/// An email that the shop sends to the customers who asked for it.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasIcon,
    halogen::HasDescription,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Newsletter {
    #[icon(Sparkles)]
    #[description("The products added to the catalog each week.")]
    NewArrivals,
    #[icon(BadgePercent)]
    #[description("Sales and coupons, a few times a month.")]
    Offers,
    #[icon(PackageCheck)]
    #[description("A product the customer looked at is in stock again.")]
    BackInStock,
}
```

A variant without a description shows its label alone. Pass the descriptions to the field using its `descriptions` method:

```rs title="src/admin/resources/customers.rs" preview="An open Newsletters select with a line of text under each newsletter."
Select::new(Customer::newsletters)
    .enum_options()
    .descriptions(Newsletter::descriptions()),
```

## What reads an enum

Name each part that you want to show. `OrderStatus::options()`, `OrderStatus::colors()` and `OrderStatus::icons()` return the pairs for a method that takes them, such as `icons` on a select.

| Where | In code | Shows |
|---|---|---|
| [Select](../forms/select.md) | `enum_options`, `icons` | Label, icon |
| [Radio](../forms/radio.md) | `enum_options`, `enum_icons` | Label, and the icon on cards |
| [Checkbox list](../forms/checkbox-list.md) | `enum_options`, `enum_icons` | Label, and the icon on cards |
| [Toggle buttons](../forms/toggle-buttons.md) | `enum_options`, `enum_colors`, `enum_icons` | Label, color, icon |
| [Text column](../tables/text-column.md) | `enum_labels`, `enum_colors`, `enum_icons` | Label, color, icon |
| [Icon column](../tables/icon-column.md) | `enum_labels`, `enum_colors`, `enum_icons` | Label, color, icon |
| [Text entry](../infolists/text-entry.md) | `enum_labels`, `enum_colors`, `enum_icons` | Label, color, icon |
| [Icon entry](../infolists/icon-entry.md) | `enum_labels`, `enum_colors`, `enum_icons` | Label, color, icon |
| [Select column](../tables/editable-columns.md) | `enum_options` | Label |
| [Select filter](../tables/filters.md#select-filter) | `enum_options` | Label |
| [Query builder](../tables/query-builder.md) | `options` | Label |
| [Grouping](../tables/grouping.md#naming-each-group) | `labels` | Label |
| [Board](../tables/board.md) | `Board::new`, `colors`, `icons` | Label, color, icon |
| [Partition chart](../widgets/charts.md) | `Partition::of` | Label |

# Icon Column

Show a status, a yes or no answer or a list of values as icons.

## Introduction

An icon column shows an icon in place of a value. For example, you may show a clock for an order awaiting payment and a truck for one that has shipped. Pass the field to `IconColumn::new`, then pass each value and its icon to `icons`:

```rs preview="A Status column with a truck for Shipped, a package for Processing and a clock for Pending."
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{IconColumn, Table};

use crate::models::{Order, OrderPolicy, OrderStatus};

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
        table.columns([IconColumn::new(Order::status).icons([
            (OrderStatus::Pending, Icon::Clock),
            (OrderStatus::Shipped, Icon::Truck),
            (OrderStatus::Processing, Icon::Package),
        ])])
    }
}
```

If your [enum has icons](../resources/enums.md#choosing-the-icons), you don't need to list them again. The `enum_icons` method reads them. The `enum_colors` and `enum_labels` methods do the same for the colors and the labels.

If a status has no icon, its cell shows a dash. If you give the same status two icons, Halogen uses the last one.

Like any [column](columns.md), an icon column may have a heading of its own and a link. To show a photo instead, use an [image column](image-column.md).

## Showing a yes or no answer

For a boolean value, use `boolean`. It shows a green check for true and a gray cross for false:

```rs preview="A Featured column with a green check for the headphones and a gray cross for the earbuds."
IconColumn::new(Product::featured).boolean(),
```

You may replace the check using `true_icon`. For example, a star can mark a featured product:

```rs preview="A Featured column with a green star for the headphones and a gray cross for the earbuds."
use halogen::Icon;
use halogen::table::{IconColumn, Table};

use crate::models::Product;

pub fn table(table: Table<Product>) -> Table<Product> {
    table.columns([IconColumn::new(Product::featured).true_icon(Icon::Star)])
}
```

To change the cross to a minus sign, use `false_icon`:

```rs preview="A Featured column with a green check for the headphones and a gray minus for the earbuds."
use halogen::Icon;
use halogen::table::{IconColumn, Table};

use crate::models::Product;

pub fn table(table: Table<Product>) -> Table<Product> {
    table.columns([IconColumn::new(Product::featured).false_icon(Icon::Minus)])
}
```

Both methods tell Halogen the value is a boolean, so you may leave out `boolean`. The same applies when you change either color.

To draw the check in another color, use `true_color`:

```rs preview="A Featured column with an amber check for the headphones and a gray cross for the earbuds."
use halogen::Color;
use halogen::table::{IconColumn, Table};

use crate::models::Product;

pub fn table(table: Table<Product>) -> Table<Product> {
    table.columns([IconColumn::new(Product::featured).true_color(Color::Warning)])
}
```

To change the color of the cross, use `false_color`:

```rs preview="A Featured column with a green check and a red cross."
use halogen::Color;
use halogen::table::{IconColumn, Table};

use crate::models::Product;

pub fn table(table: Table<Product>) -> Table<Product> {
    table.columns([IconColumn::new(Product::featured).false_color(Color::Danger)])
}
```

## Showing a stored icon

The record may store the name of an icon, for example one that your team chose with an [icon picker](../forms/icon-picker.md). If the field holds text and you don't call `icons`, the column draws the icon with that name:

```rs title="src/admin/resources/categories.rs" preview="Headphones, a speaker and a watch, each beside the name of its category."
IconColumn::new(Category::icon),
TextColumn::new(Category::name),
```

The name may be a [Lucide](https://lucide.dev/icons/) icon, such as `headphones`, or one of [your own](../panels/appearance.md#icon-sets), such as `custom:shop-icons-mark`. A screen reader reads the name in words. If no icon has that name, its place stays empty.

## Naming the icons

Does a check mean a product is featured or in stock? You may say what each icon means using `labels`:

```rs preview="A check beside Featured and a cross beside Standard."
IconColumn::new(Product::featured)
    .boolean()
    .labels([(true, "Featured"), (false, "Standard")]),
```

The label appears beside the icon, and a screen reader announces it. To save space, use `icon_only`. The label still appears when someone hovers over the icon or focuses it:

```rs preview="A check and a cross with the labels Featured and Standard available on hover or focus."
IconColumn::new(Product::featured)
    .boolean()
    .labels([(true, "Featured"), (false, "Standard")])
    .icon_only(),
```

## Choosing colors and sizes

You may give each status a color using `colors`:

```rs preview="A Status column with a truck in the primary color, a blue package and an amber clock."
IconColumn::new(Order::status).enum_icons().enum_colors(),
```

You may also give just one status a color. Here, only the clock appears in amber:

```rs preview="A Status column with an amber clock for Pending and a truck and package in the text color."
IconColumn::new(Order::status)
    .enum_icons()
    .colors([(OrderStatus::Pending, Color::Warning)]),
```

By default, icons are 20 pixels across. To show smaller icons, use `size`:

```rs preview="A Status column of small icons in the text color: a truck, a package and a clock."
IconColumn::new(Order::status)
    .enum_icons()
    .size(IconSize::Small),
```

## Using the whole record

Sometimes two orders with the same status need different icons. In that case, pass a function to `icon_with`. It runs on the server for each order. Here, a speech bubble marks open orders with a note:

```rs preview="Two processing orders, one with a speech bubble for a note and one with the usual package."
// An order that waits on a note from the customer shows a speech bubble.
IconColumn::new(Order::status)
    .enum_icons()
    .icon_with(|order: &Order| {
        (order.status.is_open() && order.notes.is_some())
            .then_some(Icon::MessageSquare)
    }),
```

If you want to [count each icon](summaries.md#counting-each-icon), give each value a fixed icon. Halogen rejects an icon count when a function chooses the icons.

You may choose the color in the same way using `color_with`. This one draws attention to an open order that's more than two days old:

```rs preview="A red clock for an overdue order and a truck in the primary color for a shipped order."
// An open order placed more than two days ago turns red.
IconColumn::new(Order::status)
    .enum_icons()
    .enum_colors()
    .color_with(|order: &Order| {
        let overdue = (laravel::now() - 48.hours()).timestamp();
        (order.status.is_open() && order.placed_at < overdue)
            .then_some(Color::Danger)
    }),
```

To show more information on hover or focus, return it from `tooltip_with`:

```rs
IconColumn::new(Order::status)
    .enum_icons()
    .tooltip_with(|order: &Order| order.status.label().text()),
```

## Showing several icons

If a customer accepts messages by email and by text, you may show both icons in one cell. Pass a list of values to `IconColumn::list` and give each item an icon:

```rs preview="A Reach by column with a mail icon and a speech bubble in the first row and mail alone in the second."
IconColumn::list(Customer::contact_channels)
    .label("Reach by")
    .enum_icons()
    .size(IconSize::Small),
```

By default, all the icons stay on one line. When space is short, `wrap` lets them continue on another:

```rs preview="Customer names beside a narrow Via column with Ethan Carter’s mail and speech bubble icons on separate lines and Poppy Turner’s mail icon."
use halogen::table::{IconColumn, IconSize, Table, TextColumn};

use crate::models::*;

pub fn table(table: Table<Customer>) -> Table<Customer> {
    table.columns((
        TextColumn::new(Customer::name),
        IconColumn::list(Customer::contact_channels)
            .label("Via")
            .enum_icons()
            .size(IconSize::TwoExtraLarge)
            .width("1%")
            .wrap(),
    ))
}
```

You can't sort by a list. The functions in [Using the whole record](#using-the-whole-record) have no effect on one either, since each item keeps its own icon.

## Checking for related records

You may show whether a customer has ever placed an order using `IconColumn::exists`. It shows a check if they have any orders and a cross otherwise:

```rs preview="A Has ordered column with a green check for Ethan Carter and a gray cross for Poppy Turner."
IconColumn::exists(Customer::orders).label("Has ordered"),
```

For other ways to show related values, including a flag on a join row, see [relationship columns](relationship-columns.md).

## Sorting by the value

You may let your team sort by the stored status behind each icon using `sortable`:

```rs preview="A Status column with a sortable header above a truck, a package and a clock."
use halogen::table::{IconColumn, Table};

use crate::models::Order;

pub fn table(table: Table<Order>) -> Table<Order> {
    table.columns([IconColumn::new(Order::status).enum_icons().sortable()])
}
```

## Available methods

An icon column also has the [methods that columns share](columns.md).

| Option | Method | Does |
|---|---|---|
| Value | `IconColumn::new` | Read a value from the record, or draw the icon it names. |
| Icons | `icons`, `enum_icons` | Choose an icon for each value. |
| Colors | `colors`, `enum_colors` | Choose a color for each value. |
| Names | `labels`, `enum_labels`, `icon_only` | Name each icon and choose when to show the label. |
| Size | `size` | Change the size of the icons. |
| Boolean | `boolean` | Show a check or a cross. |
| Boolean icons | `true_icon`, `false_icon` | Replace either symbol. |
| Boolean colors | `true_color`, `false_color` | Change either color. |
| Record | `icon_with`, `color_with`, `tooltip_with` | Choose an icon, color or tooltip for each row. |
| List | `IconColumn::list`, `wrap` | Show an icon for each item and allow wrapping. |
| Relationship | `IconColumn::exists` | Show whether any related record exists. |

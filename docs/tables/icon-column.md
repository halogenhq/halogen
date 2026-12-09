---
title: IconColumn
description: Display typed values, boolean states, list items or relationship existence as icons.
type: reference
related:
  - tables/column-basics
  - tables/text-column
  - tables/relationship-columns
  - panels/icons
  - testing/tables
prerequisites:
  - tables
filament: IconColumn
---

`IconColumn` represents scalar values, booleans, list items and the existence of related records with icons.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A list of orders: each number beside its status as a colored icon, a truck, a package and a clock."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{IconColumn, Table, TextColumn};
use halogen::{HasColor, HasIcon};

use crate::models::{Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number).searchable(),
            IconColumn::new(Order::status)
                .icons(OrderStatus::icons())
                .colors(OrderStatus::colors()),
        ))
    }
}
# fn main() {}
```

Use `OrderStatus`'s `HasIcon` and `HasColor` mappings to share the status appearance across the panel. Values without an icon mapping display a dash.

**Binds to:** any column through `new`, a list through [`IconColumn::list`](#iconcolumnlist), or a relation through [`IconColumn::exists`](#iconcolumnexists).

**Compiles only on:** `bool` for boolean methods, and list columns for `wrap`.

<details>
<summary><code>boolean()</code> requires a <code>bool</code> column</summary>

```text
error[E0277]: a boolean component can't show a column of type `i32`
  --> src/admin/resources/products.rs:16:56
   |
16 |         table.columns((IconColumn::new(Product::stock).boolean(),))
   |                                                        ^^^^^^^ this column isn't `bool`
   |
   = help: the trait `halogen::Boolean` is not implemented for `i32`
   = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`icons`](#icons) | `(value, Icon)` pairs | Picks the icon of each value |
| [`colors`](#colors) | `(value, Color)` pairs | Colors the icon of each value |
| [`size`](#size) | `IconSize` | Sizes the icons |
| [`boolean`](#boolean) | | Draws `true` as a check and `false` as a cross |
| [`true_icon`](#true_icon), [`false_icon`](#false_icon) | `Icon` | Restyles either side of a boolean |
| [`true_color`](#true_color), [`false_color`](#false_color) | `Color` | Recolors either side of a boolean |
| [`icon_using`](#icon_using) | `Fn(&Order) -> Option<Icon>` | Picks each record's icon |
| [`color_using`](#color_using) | `Fn(&Order) -> Option<Color>` | Picks each record's color |
| [`tooltip_using`](#tooltip_using) | `Fn(&Order) -> impl Into<Option<String>>` | Gives each record's icon a tooltip |
| [`sortable`](#sortable) | | Lets users sort by the column |
| [`IconColumn::list`](#iconcolumnlist) | a list column | One icon per item of a list |
| [`wrap`](#wrap) | | Wraps a list's icons onto more lines |
| [`IconColumn::exists`](#iconcolumnexists) | a relation | A check when the record has related records |

For labels, widths and visibility, use [Column basics](column-basics.md).

## Icons by value

### `icons`

Map each typed value to an icon. A later entry for a value replaces its earlier mapping. Use `Icon::Truck` for a built-in icon or `Icon::custom("gift-wrap")` for an asset-module icon. [Icons](../panels/icons.md) describes registration. The value supplies the accessible name.

```rust,standalone_crate {preview="A Status column with a truck for Shipped, a package for Processing and a clock for Pending."}
# use app::models::Order;
# use halogen::table::IconColumn;
# use halogen::Icon;
# use app::models::OrderStatus;
# fn main() {
IconColumn::new(Order::status).icons([
    (OrderStatus::Pending, Icon::Clock),
    (OrderStatus::Shipped, Icon::Truck),
    (OrderStatus::Processing, Icon::Package),
]);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icons)

### `colors`

Map values to panel [colors](../panels/colors.md). Icons without a color mapping inherit the text color. This mapping colors the pending order’s clock amber.

```rust,standalone_crate {preview="A Status column with an amber clock for Pending and a truck and package in the text color."}
# use app::models::{Order, OrderStatus};
# use halogen::table::IconColumn;
# use halogen::{Color, HasIcon};
# fn main() {
IconColumn::new(Order::status)
    .icons(OrderStatus::icons())
    .colors([(OrderStatus::Pending, Color::Warning)]);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.colors)

### `size`

Set an `IconSize` between `ExtraSmall` at 12 pixels and `TwoExtraLarge` at 32 pixels. The renderer uses 20 pixels when no size is set.

```rust,standalone_crate {preview="A Status column of small icons in the text color: a truck, a package and a clock."}
# use app::models::{Order, OrderStatus};
# use halogen::table::{IconColumn, IconSize};
# use halogen::HasIcon;
# fn main() {
IconColumn::new(Order::status)
    .icons(OrderStatus::icons())
    .size(IconSize::Small);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.size)

## Booleans

### `boolean`

Render `true` as a green success check and `false` as a red danger cross. Their accessible names are the localized **Yes** and **No**. The column must hold `bool`.

```rust,standalone_crate {preview="A Featured column with a green check for the headphones and a red cross for the earbuds."}
# use app::models::Product;
# use halogen::table::IconColumn;
# fn main() {
IconColumn::new(Product::featured).boolean();
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.boolean)

### `true_icon`

Set the icon for `true`. Calling this method also enables boolean rendering.

```rust,standalone_crate {preview="A Featured column with a green star for the headphones and a red cross for the earbuds."}
# use app::models::{Product};
use halogen::table::IconColumn;
use halogen::Icon;
# fn main() {
IconColumn::new(Product::featured).true_icon(Icon::Star);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.true_icon)

### `false_icon`

Set the icon for `false`. Calling this method also enables boolean rendering.

```rust,standalone_crate {preview="A Featured column with a green check for the headphones and a red minus for the earbuds."}
# use app::models::{Product};
use halogen::table::IconColumn;
use halogen::Icon;
# fn main() {
IconColumn::new(Product::featured).false_icon(Icon::Minus);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.false_icon)

### `true_color`

Set the color for `true`. Calling this method also enables boolean rendering.

```rust,standalone_crate {preview="A Featured column with an amber check for the headphones and a red cross for the earbuds."}
# use app::models::{Product};
use halogen::table::IconColumn;
use halogen::Color;
# fn main() {
IconColumn::new(Product::featured).true_color(Color::Warning);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.true_color)

### `false_color`

Set the color for `false`. Calling this method also enables boolean rendering.

```rust,standalone_crate {preview="A Featured column with a green check for the headphones and a gray cross for the earbuds."}
# use app::models::{Product};
use halogen::table::IconColumn;
use halogen::Color;
# fn main() {
IconColumn::new(Product::featured).false_color(Color::Gray);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.false_color)

## Icons per record

The server runs these closures for each returned row. A scalar override replaces its value mapping; `None` keeps the mapping. Closures can read attributes outside the table. List items keep their value mappings.

### `icon_using`

Choose a scalar cell’s icon from its record.

```rust,standalone_crate
# use app::models::{Order, OrderStatus};
# use halogen::table::IconColumn;
# use halogen::{HasIcon, Icon};
# fn main() {
// An order that waits on a note from the customer shows a speech bubble.
IconColumn::new(Order::status)
    .icons(OrderStatus::icons())
    .icon_using(|order: &Order| {
        (order.status.is_open() && order.notes.is_some())
            .then_some(Icon::MessageSquare)
    });
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icon_using)

### `color_using`

Choose a scalar cell’s color from its record.

```rust,standalone_crate
# use app::models::{Order, OrderStatus};
# use halogen::table::IconColumn;
# use halogen::{Color, HasColor, HasIcon};
# use laravel::time::ToSpan;
# fn main() {
// An open order placed more than two days ago turns red.
IconColumn::new(Order::status)
    .icons(OrderStatus::icons())
    .colors(OrderStatus::colors())
    .color_using(|order: &Order| {
        let overdue = (laravel::now() - 48.hours()).timestamp();
        (order.status.is_open() && order.placed_at < overdue).then_some(Color::Danger)
    });
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.color_using)

### `tooltip_using`

Return a `String` or `Option<String>` for the scalar icon’s hover and focus text.

```rust,standalone_crate
# use app::models::{Order, OrderStatus};
# use halogen::table::IconColumn;
# use halogen::{HasIcon, HasLabel};
# fn main() {
IconColumn::new(Order::status)
    .icons(OrderStatus::icons())
    .tooltip_using(|order: &Order| order.status.label());
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.tooltip_using)

## Sorting

### `sortable`

Allow sorting by the stored scalar value. Lists and existence columns cannot sort. [Sort a table](sort.md) describes sort levels and query strings.

```rust,standalone_crate {preview="A Status column with a sortable header above a truck, a package and a clock."}
# use app::models::{Order, OrderStatus};
use halogen::table::IconColumn;
use halogen::HasIcon;
# fn main() {
IconColumn::new(Order::status).icons(OrderStatus::icons()).sortable();
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.sortable)

## IconColumn::list

Render one icon for each item in a list. `icons` and `colors` take the item type, such as `ContactChannel`. An empty list displays a dash. Set `size` and `wrap` to control the icons’ arrangement. List columns cannot sort.

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="Customers with a Reach by column of small icons: a mail and a speech bubble for Ethan Carter, a mail for Poppy Turner."}
# use app::*;
use halogen::HasIcon;
use halogen::form::{Form, TextInput};
use halogen::table::{IconColumn, IconSize, Table, TextColumn};

use crate::models::{ContactChannel, Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required().max_length(255),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name).searchable(),
            IconColumn::list(Customer::contact_channels)
                .label("Reach by")
                .icons(ContactChannel::icons())
                .size(IconSize::Small),
        ))
    }
}
# fn main() {}
```

### `wrap`

Let a list continue onto additional lines when the cell is narrow. This method belongs to `IconColumn::list`. Here, the two 32-pixel icons exceed the width of the **Via** header, so Ethan’s mail and speech bubble occupy separate lines:

```rust,standalone_crate {preview="Customer names beside a narrow Via column with Ethan Carter’s mail and speech bubble icons on separate lines and Poppy Turner’s mail icon."}
# use app::*;
use halogen::table::{IconColumn, IconSize, Table, TextColumn};
use crate::models::*;
use halogen::HasIcon;

fn table(table: Table<Customer>) -> Table<Customer> {
    table.columns((
        TextColumn::new(Customer::name),
        IconColumn::list(Customer::contact_channels)
            .label("Via")
            .icons(ContactChannel::icons())
            .size(IconSize::TwoExtraLarge)
            .width("1%")
            .wrap(),
    ))
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.wrap)

## IconColumn::exists

Show a boolean check or cross for the presence of related records. Boolean appearance methods apply. The resource names the column `{relation}_exists`, such as `orders_exists`, and loads the page’s answers in one additional query.

[Relationship and aggregate columns](relationship-columns.md) describes the other aggregates.

```rust,standalone_crate {preview="A Has ordered column with a green check for both customers."}
# use app::models::Customer;
# use halogen::table::IconColumn;
# fn main() {
IconColumn::exists(Customer::orders).label("Has ordered");
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.exists)

## Testing

Scalar closures serialize their overrides into each record’s `$cells` key. A cell without overrides has no entry. Assert the resulting values with [`equals`](../testing/tables.md):

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn an_order_left_open_for_days_turns_red(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let placed_at = (laravel::now() - 72.hours()).timestamp();
    create!(Order::factory() { placed_at: placed_at }).await?;

    app.halogen()
        .index::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_halogen()
        .equals("records.data.0.$cells.status.color", "danger");
    Ok(())
}
```

## See also

- Reference: [`TextColumn`](text-column.md), including colored text badges
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- Reference: [Icons](../panels/icons.md)
- Testing: [Test tables](../testing/tables.md)
- [`IconColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html)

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

`IconColumn` displays scalar values, boolean states, list items and relationship existence as icons.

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

`OrderStatus` supplies shared mappings through `HasIcon` and `HasColor`, keeping status displays consistent. A value without an icon appears as a dash.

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

Shared labels, widths and visibility are documented in [Column basics](column-basics.md).

## Icons by value

### `icons`

Map typed values to icons. Later entries replace earlier ones for the same value. Use a built-in variant such as `Icon::Truck` or an asset-module name such as `Icon::custom("gift-wrap")`. [Icons](../panels/icons.md) covers registration. An icon's accessible name is its value.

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

Map typed values to panel [colors](../panels/colors.md). Unmapped icons inherit the text color; this mapping makes the pending order's clock amber.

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

Choose an `IconSize`, ranging from `ExtraSmall` at 12 pixels to `TwoExtraLarge` at 32 pixels. Unspecified icons are 20 pixels.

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

Show `true` as a success check and `false` as a danger cross. The accessible names are localized **Yes** and **No**. This method requires a `bool` column.

```rust,standalone_crate {preview="A Featured column with a green check for the headphones and a red cross for the earbuds."}
# use app::models::Product;
# use halogen::table::IconColumn;
# fn main() {
IconColumn::new(Product::featured).boolean();
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.boolean)

### `true_icon`

Replace the icon for `true` and enable boolean rendering.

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

Replace the icon for `false` and enable boolean rendering.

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

Choose the color for `true` and enable boolean rendering.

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

Choose the color for `false` and enable boolean rendering.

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

Closures run on the server for each returned row. Their icons and colors override scalar value mappings; returning `None` keeps the mapping. A closure can read attributes absent from the table. List items retain their value mappings.

### `icon_using`

Choose a scalar cell icon from its complete record.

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

Choose a scalar cell color from its complete record.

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

Supply hover and focus text for a scalar cell. Return `String` or `Option<String>` to explain a status icon.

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

Enable sorting by a stored scalar value. List and existence columns cannot use this method. [Sort a table](sort.md) describes the URL and sort levels.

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

Draw one icon per list item. `icons` and `colors` accept the item type, such as `ContactChannel`. Empty lists show a dash. `size` and `wrap` control the arrangement; lists cannot sort.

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

Allow list icons to continue onto more lines in a narrow cell. This method belongs to `IconColumn::list`. The narrow width makes Ethan's two contact icons wrap:

```rust,standalone_crate {preview="Customer names beside a narrow Reach by column with Ethan Carter’s mail and speech bubble icons on separate lines and Poppy Turner’s mail icon."}
# use app::*;
use halogen::table::{IconColumn, Table, TextColumn};
use crate::models::*;
use halogen::HasIcon;

fn table(table: Table<Customer>) -> Table<Customer> {
    table.columns((
        TextColumn::new(Customer::name),
        IconColumn::list(Customer::contact_channels)
            .label("Reach by")
            .icons(ContactChannel::icons())
            .width("1%")
            .wrap(),
    ))
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.wrap)

## IconColumn::exists

Draw a boolean check or cross for whether related records exist. Boolean appearance methods apply. The resource names the column `{relation}_exists`, such as `orders_exists`, and loads the page's answers with one additional query.

[Relationship and aggregate columns](relationship-columns.md) covers other aggregates.

```rust,standalone_crate {preview="A Has ordered column with a green check for both customers."}
# use app::models::Customer;
# use halogen::table::IconColumn;
# fn main() {
IconColumn::exists(Customer::orders).label("Has ordered");
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.exists)

## Testing

Scalar closures put their results in each record's `$cells` key. Cells without overrides omit their entry. Use [`equals`](../testing/tables.md) to inspect those values:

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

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

`IconColumn` represents values with icons, including boolean states, list items and the existence of related records.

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

The orders list uses the icons and colors supplied by `OrderStatus`. Its `HasIcon` and `HasColor` implementations keep those mappings consistent with other status displays. Values without an icon display a dash.

**Binds to:** any column with `new`, a list with [`IconColumn::list`](#iconcolumnlist), or a relation with [`IconColumn::exists`](#iconcolumnexists).

**Compiles only on:** `bool` for boolean methods, and list columns for `wrap`.

<details>
<summary><code>boolean()</code> on a column that isn't <code>bool</code></summary>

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

`IconColumn` also accepts the shared [column options](column-basics.md).

## Icons by value

### `icons`

Maps typed values to icons. Later entries replace earlier entries for the same value. Use a built-in icon such as `Icon::Truck` or an asset-module name such as `Icon::custom("gift-wrap")`. [Icons](../panels/icons.md) describes registration. Each icon's accessible name is its value.

```rust,standalone_crate
# use app::models::Order;
# use halogen::table::IconColumn;
# use halogen::{HasIcon, Icon};
# use app::models::OrderStatus;
# fn main() {
IconColumn::new(Order::status).icons([
    (OrderStatus::Pending, Icon::Clock),
    (OrderStatus::Shipped, Icon::Truck),
    (OrderStatus::Delivered, Icon::PackageCheck),
]);
# let _ = OrderStatus::icons();
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icons)

### `colors`

Maps typed values to panel [colors](../panels/colors.md). Unmapped icons inherit the text color.

```rust,standalone_crate
# use app::models::{Order, OrderStatus};
# use halogen::table::IconColumn;
# use halogen::{Color, HasIcon};
# fn main() {
IconColumn::new(Order::status)
    .icons(OrderStatus::icons())
    .colors([(OrderStatus::Cancelled, Color::Danger)]);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.colors)

### `size`

Sets `IconSize`, from `ExtraSmall` at 12 pixels to `TwoExtraLarge` at 32 pixels. Unspecified icons are 20 pixels.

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

Displays `true` as a success check and `false` as a danger cross. Accessible names use localized **Yes** and **No**. This requires a `bool` value.

```rust,standalone_crate {preview="A Featured column with a green check for the headphones and a red cross for the earbuds."}
# use app::models::Product;
# use halogen::table::IconColumn;
# fn main() {
IconColumn::new(Product::featured).boolean();
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.boolean)

### `true_icon`

Replaces the icon for `true`. Calling this also enables boolean rendering.

```rust,standalone_crate {preview="An On the home page column with an amber star for the headphones and a gray minus for the earbuds."}
# use app::models::Product;
# use halogen::table::IconColumn;
# use halogen::{Color, Icon};
# fn main() {
IconColumn::new(Product::featured)
    .label("On the home page")
    .true_icon(Icon::Star)
    .true_color(Color::Warning)
    .false_icon(Icon::Minus)
    .false_color(Color::Gray);
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.true_icon)

### `false_icon`

Replaces the icon for `false` and enables boolean rendering, like [`true_icon`](#true_icon).

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.false_icon)

### `true_color`

Replaces the success color for `true` and enables boolean rendering.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.true_color)

### `false_color`

Replaces the danger color for `false` and enables boolean rendering.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.false_color)

## Icons per record

Per-record closures run on the server for each returned row. For a scalar cell, returned icons and colors override value mappings; `None` keeps the mapped setting. Attributes read by a closure need not appear as columns. List items use their value mappings.

### `icon_using`

Selects the icon for a scalar cell from the complete record.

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

Selects the color for a scalar cell from the complete record.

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

Computes a scalar cell's hover and focus explanation. The closure can return `String` or `Option<String>`, making a status label available beside an unfamiliar icon.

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

Enables sorting by the stored column value. List and existence constructors do not offer this method. [Sort a table](sort.md) explains the URL and sort levels.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.sortable)

## IconColumn::list

Displays one icon per list item. `icons` and `colors` take the item type, such as `ContactChannel`. Empty lists display a dash. Use `size` and `wrap` to arrange the icons; list columns cannot sort.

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

Allows list icons to continue onto additional lines when the cell is too narrow. This method is available on `IconColumn::list`.

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.wrap)

## IconColumn::exists

Displays a boolean check or cross for the existence of related records. Boolean appearance methods apply. The resource names the column `{relation}_exists`, such as `orders_exists`, and loads each page's answers in one additional query.

[Relationship and aggregate columns](relationship-columns.md) covers the other aggregates.

```rust,standalone_crate {preview="A Has ordered column with a green check for both customers."}
# use app::models::Customer;
# use halogen::table::IconColumn;
# fn main() {
IconColumn::exists(Customer::orders).label("Has ordered");
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.exists)

## Testing

Scalar-cell closure results appear under each record's `$cells` key. Cells without an override omit their entry. Use [`equals`](../testing/tables.md) to inspect the response.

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

- Reference: [`TextColumn`](text-column.md), whose `badge` shows a value as colored text
- Reference: [Relationship and aggregate columns](relationship-columns.md)
- Reference: [Icons](../panels/icons.md)
- Testing: [Test tables](../testing/tables.md)
- [`IconColumn` on docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html)

---
title: IconColumn
description: A table column that shows a value as an icon, a boolean as a check or a cross, a list as a row of icons.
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
preview: "A list of orders: each number beside its status as a colored icon, a truck, a package and a clock."
---

`IconColumn` is a table column that draws each value as an icon: an enum's variant as its icon, a `bool` as a check or a cross, a list as one icon per item, or whether a record has related records.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

Each order's status shows as its icon in its color: a clock in the warning color for a pending order, a truck for a shipped one. `OrderStatus::icons()` and `OrderStatus::colors()` come from the enum's `#[icon(..)]` and `#[color(..)]` attributes, so the icons match the status's badges and buttons everywhere else in the panel. A value without an icon shows a dash.

**Binds to:** a column of any type with `IconColumn::new`; a list, `Vec<T>` or `Json<Vec<T>>` or an `Option` of one, with [`IconColumn::list`](#iconcolumnlist); a relation with [`IconColumn::exists`](#iconcolumnexists).

**Compiles only on those columns.** The boolean options take a `bool` column, and `wrap` takes a list:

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

`IconColumn` also takes every [column option](column-basics.md), such as `label`, `toggleable` and `visible_from`.

## Icons by value

### `icons`

Picks the icon that each value shows, as `(value, Icon)` pairs. The values are the column's own type, so an enum column takes its variants, and a later pair for the same value replaces the earlier one. An icon is one of lucide's, as `Icon::Truck`, or one that your asset module registers, as `Icon::custom("gift-wrap")` (see [Icons](../panels/icons.md)).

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

Screen readers name each icon by its value. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icons)

### `colors`

Colors each value's icon, as `(value, Color)` pairs, with the panel's [colors](../panels/colors.md): `Primary`, `Success`, `Warning`, `Danger`, `Info`, `Gray` and the others. A value without a color draws in the text's color.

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

Sizes the icons, from `IconSize::ExtraSmall`, 12 pixels, to `IconSize::TwoExtraLarge`, 32 pixels. Without it, the icons are 20 pixels.

```rust,standalone_crate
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

Draws `true` as a check in the success color and `false` as a cross in the danger color. Screen readers read them as Yes and No in the user's language. Only on a `bool` column.

```rust,standalone_crate
# use app::models::Product;
# use halogen::table::IconColumn;
# fn main() {
IconColumn::new(Product::featured).boolean();
# }
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.boolean)

### `true_icon`

The icon of `true`, a check unless set. It makes the column boolean by itself, so `boolean()` isn't needed beside it.

```rust,standalone_crate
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

The icon of `false`, a cross unless set. It makes the column boolean, as [`true_icon`](#true_icon) does. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.false_icon)

### `true_color`

The color of `true`, `Color::Success` unless set. It makes the column boolean. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.true_color)

### `false_color`

The color of `false`, `Color::Danger` unless set. It makes the column boolean. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.false_color)

## Icons per record

The options above key the icon and its color by the value. Three closures give each record's cell its own look instead, from the whole record. They run on the server, once for each row of the page in view, so they can read columns that the table doesn't show, and those columns never leave the server. Each returns an `Option`, and for `None` the cell keeps what the options by value give it.

### `icon_using`

Picks the record's icon, in place of the icon by value.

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

Picks the record's color, in place of the color by value.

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

Gives the record's icon a tooltip, which shows on hover and on keyboard focus. An icon alone can be hard to read, so the status's label in a tooltip helps a user who doesn't know the icons yet.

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

The closure returns a `String` or an `Option<String>`. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.tooltip_using)

## Sorting

### `sortable`

Lets users sort the list by the column's stored value. A column of `IconColumn::list` or `IconColumn::exists` has no `sortable`. [Sort a table](sort.md) covers the sort levels and the URL. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.sortable)

## IconColumn::list

Draws an icon for each item of a list column, keyed by item, on one line. A customer agrees to be contacted by email, SMS or phone, and the customers list shows the channels as icons:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

`icons` and `colors` take the items' type, here `ContactChannel`, and an empty list shows a dash. The column takes `size`, the closures and `wrap`, and has no `sortable`.

### `wrap`

Wraps a list's icons onto more lines when the column is narrower than they are, rather than keeping them on one. Only on `IconColumn::list`. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.wrap)

## IconColumn::exists

Shows a check when the record has at least one related record, and a cross when it has none. The column is boolean, so it takes the four boolean options, and it is named after the relation with `_exists`, as `orders_exists`. Each page of the list loads its answers with one more query.

```rust,standalone_crate
# use app::models::Customer;
# use halogen::table::IconColumn;
# fn main() {
IconColumn::exists(Customer::orders).label("Has ordered");
# }
```

[Relationship and aggregate columns](relationship-columns.md) covers the counts, sums and averages beside it. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.exists)

## Testing

A list's page carries what the closures gave each cell under the row's `$cells` key, which [`equals`](../testing/tables.md) checks. A cell that no closure changed carries nothing there:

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

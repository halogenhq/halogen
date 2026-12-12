---
title: IconColumn
description: Display typed values, boolean states, list items or relationship existence as icons, named by labels beside them or on hover.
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

`IconColumn` represents stored values and relationship presence with mapped icons.

## Usage

Use the order status’s shared icon and color mappings to distinguish its stage in the list.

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

**Binds to:** Stored scalar values, list items through `IconColumn::list`, and relations through `IconColumn::exists`. Boolean methods require `bool`; list wrapping requires the list constructor.

**Compiles only on:** booleans for boolean options and lists for the list constructor. Scalar value mappings must serialize.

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Value icons](#icons) | `icons` | `(value, Icon)` pairs | Picks the icon of each value. |
| [Value colors](#colors) | `colors` | `(value, Color)` pairs | Colors the icon of each value. |
| [Value labels](#labels) | `labels` | `(value, label)` pairs | Names the icon of each value. |
| [Icons only](#icon_only) | `icon_only` | — | Moves the labels into tooltips. |
| [Size](#size) | `size` | `IconSize` | Sizes the icons. |
| [Boolean display](#boolean) | `boolean` | — | Draws `true` as a check and `false` as a cross. |
| [True icon](#true_icon) | `true_icon` | `Icon` | Restyles either side of a boolean. |
| [False icon](#false_icon) | `false_icon` | `Icon` | Restyles either side of a boolean. |
| [True color](#true_color) | `true_color` | `Color` | Recolors either side of a boolean. |
| [False color](#false_color) | `false_color` | `Color` | Recolors either side of a boolean. |
| [Record icons](#icon_with) | `icon_with` | `Fn(&Order) -> Option<Icon>` | Picks each record's icon. |
| [Record colors](#color_with) | `color_with` | `Fn(&Order) -> Option<Color>` | Picks each record's color. |
| [Record tooltips](#tooltip_with) | `tooltip_with` | `Fn(&Order) -> impl Into<Option<String>>` | Gives each record's icon a tooltip. |
| [Sorting](#sortable) | `sortable` | — | Lets users sort by the column. |
| [List of icons](#iconcolumnlist) | `IconColumn::list` | a list column | One icon per item of a list. |
| [Wrapping](#wrap) | `wrap` | — | Wraps a list's icons onto more lines. |
| [Related record presence](#iconcolumnexists) | `IconColumn::exists` | a relation | A check when the record has related records. |

Also use the shared [column options](column-basics.md).

## Icons by value

### Value icons [#icons]

Supply `(value, Icon)` pairs to give each value a recognizable symbol. Repeated keys replace earlier icons. Values without a matching icon have no icon.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icons)

### Value colors [#colors]

Provide `(value, Color)` pairs keyed by the column’s value type. A repeated key replaces its earlier mapping. Enums implementing `HasColor` can supply their shared mapping with `colors()`.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.colors)

### Value labels [#labels]

Supply `(value, label)` pairs to name each value's icon. The label shows beside its icon, and assistive technology reads it in the icon's place. A repeated key replaces its earlier label. A boolean column takes `true` and `false` as its keys, as in `.labels([(true, "Featured"), (false, "Not featured")])`. Without a label, an icon is named by its value, and a boolean's by yes or no in the viewer's language.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.labels)

### Icons only [#icon_only]

Call `icon_only()` beside `labels` to keep the cells narrow: each icon shows alone, its label shows in a tooltip on hover and keyboard focus, and the label stays the icon's accessible name.

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icon_only)

### Size

Set `IconSize` from `ExtraSmall` at 12 pixels to `TwoExtraLarge` at 32 pixels. The default `Large` is 20 pixels.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.size)

## Booleans

### Boolean display [#boolean]

Call `boolean()` on a boolean value to show a success-colored check for true and a danger-colored cross for false. Accessible names retain the meaning without relying on color.

```rust,standalone_crate {preview="A Featured column with a green check for the headphones and a red cross for the earbuds."}
# use app::models::Product;
# use halogen::table::IconColumn;
# fn main() {
IconColumn::new(Product::featured).boolean();
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.boolean)

### True icon [#true_icon]

Set `true_icon` to replace the check used for true. This also selects boolean rendering.

```rust,standalone_crate {preview="A Featured column with a green star for the headphones and a red cross for the earbuds."}
# use app::models::{Product};
use halogen::table::IconColumn;
use halogen::Icon;
# fn main() {
IconColumn::new(Product::featured).true_icon(Icon::Star);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.true_icon)

### False icon [#false_icon]

Set `false_icon` to replace the cross used for false. This also selects boolean rendering.

```rust,standalone_crate {preview="A Featured column with a green check for the headphones and a red minus for the earbuds."}
# use app::models::{Product};
use halogen::table::IconColumn;
use halogen::Icon;
# fn main() {
IconColumn::new(Product::featured).false_icon(Icon::Minus);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.false_icon)

### True color [#true_color]

Set `true_color` to replace the success color for true. This also selects boolean rendering.

```rust,standalone_crate {preview="A Featured column with an amber check for the headphones and a red cross for the earbuds."}
# use app::models::{Product};
use halogen::table::IconColumn;
use halogen::Color;
# fn main() {
IconColumn::new(Product::featured).true_color(Color::Warning);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.true_color)

### False color [#false_color]

Set `false_color` to replace the danger color for false. This also selects boolean rendering.

```rust,standalone_crate {preview="A Featured column with a green check for the headphones and a gray cross for the earbuds."}
# use app::models::{Product};
use halogen::table::IconColumn;
use halogen::Color;
# fn main() {
IconColumn::new(Product::featured).false_color(Color::Gray);
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.false_color)

## Icons per record

### Record icons [#icon_with]

Compute an icon on the server with a typed record closure returning `Option<Icon>`. A value overrides the fixed icon or value mapping; `None` leaves it in effect.

```rust,standalone_crate
# use app::models::{Order, OrderStatus};
# use halogen::table::IconColumn;
# use halogen::{HasIcon, Icon};
# fn main() {
// An order that waits on a note from the customer shows a speech bubble.
IconColumn::new(Order::status)
    .icons(OrderStatus::icons())
    .icon_with(|order: &Order| {
        (order.status.is_open() && order.notes.is_some())
            .then_some(Icon::MessageSquare)
    });
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.icon_with)

### Record colors [#color_with]

Compute a color with a typed record closure returning `Option<Color>`. It runs on the server for each returned row and overrides a fixed or mapped color when present.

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
    .color_with(|order: &Order| {
        let overdue = (laravel::now() - 48.hours()).timestamp();
        (order.status.is_open() && order.placed_at < overdue).then_some(Color::Danger)
    });
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.color_with)

### Record tooltips [#tooltip_with]

Compute hover and focus text with a typed record closure. Return text or optional text. Record-dependent overrides are carried with that record’s cell data.

```rust,standalone_crate
# use app::models::{Order, OrderStatus};
# use halogen::table::IconColumn;
# use halogen::{HasIcon, HasLabel};
# fn main() {
IconColumn::new(Order::status)
    .icons(OrderStatus::icons())
    .tooltip_with(|order: &Order| order.status.label());
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.tooltip_with)

## Sorting

### Sorting [#sortable]

Calling `sortable()` exposes the stored value in the header and **Sort by** menu. The server accepts only declared sorts. See [Sort a table](sort.md) for defaults, multiple levels and stable page ordering.

```rust,standalone_crate {preview="A Status column with a sortable header above a truck, a package and a clock."}
# use app::models::{Order, OrderStatus};
use halogen::table::IconColumn;
use halogen::HasIcon;
# fn main() {
IconColumn::new(Order::status).icons(OrderStatus::icons()).sortable();
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.sortable)

## List of icons [#iconcolumnlist]

Construct `IconColumn::list` over a typed list and map its item values with `icons` and `colors`. Empty lists use the empty display. List columns cannot sort.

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

### Wrapping [#wrap]

Call `wrap()` to let the list continue on additional lines when the available width is narrow. The original values remain complete.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.wrap)

## Related record presence [#iconcolumnexists]

Pass a relation path to `IconColumn::exists` inside the resource’s table. The result is a boolean icon named `{relation}_exists`; one additional query supplies the page’s answers. Boolean appearance options apply.

```rust,standalone_crate {preview="A Has ordered column with a green check for both customers."}
# use app::models::Customer;
# use halogen::table::IconColumn;
# fn main() {
IconColumn::exists(Customer::orders).label("Has ordered");
# }
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.IconColumn.html#method.exists)

## Testing

Compare scalar values and the per-record overrides under `$cells`. A record with no overrides has no entry there. The browser uses those values to draw the icon. [Test tables](../testing/tables.md) covers `equals` and typed list requests.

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

- How-to: [Lay out a table on every screen](layout.md)
- Reference: [Column basics](column-basics.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)

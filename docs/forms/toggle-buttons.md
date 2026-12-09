---
title: ToggleButtons
description: A field that picks one option, or several, from buttons that carry each option's color and icon, joined into one control or spaced apart.
type: reference
related:
  - forms/radio
  - forms/select
  - forms/toggle
  - forms/field-basics
  - testing/forms
prerequisites:
  - forms
filament: ToggleButtons
preview: A product's form ending in its status as three joined buttons, Draft, Active and Archived, with Active chosen.
---

`ToggleButtons` presents selectable options as buttons with labels, colors and icons.

![An order's status as five joined buttons, Pending, Processing, Shipped, Delivered and Cancelled, with Shipped chosen in the primary color and a truck icon](/previews/forms/toggle-buttons.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Derive, Form, Select, TextInput, ToggleButtons};
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasIcon, HasOptions};

use crate::models::{Category, Product, ProductPolicy, ProductStatus};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::slug)
                .derive_from(Product::name, Derive::Slug)
                .required()
                .unique(),
            TextInput::new(Product::sku).label("SKU").required().max_length(32).unique(),
            TextInput::new(Product::price).prefix("$").required().min_value(0.0),
            Select::tree(Product::category_id, Category::name, Category::parent_id)
                .required(),
            ToggleButtons::new(Product::status)
                .options(ProductStatus::options())
                .colors(ProductStatus::colors())
                .icons(ProductStatus::icons())
                .default(ProductStatus::Draft)
                .grouped(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

Shop's product statuses supply labels, colors and icons through their enum traits. The form saves the chosen variant's serde value and rejects values outside the options.

**Binds to:** writable scalar or list columns, including nullable columns. List columns allow several selections.

**Compiles only on:** list columns for `multiple` and boolean columns for `boolean`. Hiding button labels requires calling `tooltips` first.

<details>
<summary>Hiding labels before declaring tooltips</summary>

```text
error[E0599]: no method named `hidden_button_labels` found for struct `halogen::form::ToggleButtons<Order, OrderStatus>` in the current scope
 --> src/admin/resources/orders.rs:7:75
  |
7 |         ToggleButtons::new(Order::status).options(OrderStatus::options()).hidden_button_labels(),
  |         ---------------------------------                                 ^^^^^^^^^^^^^^^^^^^^ private field, not a method
  |         |
  |         method `hidden_button_labels` is available on `halogen::form::ToggleButtons<Order, OrderStatus>`
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`options`](#options-1) | `(value, label)` pairs | Sets the options, in order |
| [`boolean`](#boolean) | | Offers **Yes** and **No** on a `bool` column |
| [`default`](#default), [`default_with`](#default_with) | a value, or `Fn(&User) -> value` | The option a create form starts with |
| [`multiple`](#multiple) | | Picks several options |
| [`colors`](#colors) | `(value, Color)` pairs | Each button's color while it is chosen |
| [`icons`](#icons) | `(value, Icon)` pairs | An icon on each button |
| [`tooltips`](#tooltips) | `(value, text)` pairs | A tooltip on each button |
| [`hidden_button_labels`](#hidden_button_labels) | | Shows each button's icon alone |
| [`disable_option_when`](#disable_option_when) | `Fn(&str) -> bool` | Shows some buttons without letting anyone press them |
| [`grouped`](#grouped) | | Joins the buttons into one control |
| [`columns`](#columns) | a number, or `Responsive` | Lays the buttons out in columns |
| [`grid_direction`](#grid_direction) | `GridDirection` | Fills the columns across or down |
| [`size`](#size) | `ActionSize` | Sizes the buttons |
| [`full_width`](#full_width) | | Stretches the buttons across the field |

`ToggleButtons` also takes every [field option](field-basics.md).

## Options and values

### `options`

Declares `(value, label)` pairs in display order. Values must match the scalar column or list item type. For an enum deriving `HasOptions`, pass its `options()`.

```rust,standalone_crate
# use app::*;
# use halogen::HasOptions;
# use halogen::form::{Form, ToggleButtons};
# use crate::models::{Order, OrderStatus};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
ToggleButtons::new(Order::status).options(OrderStatus::options())
#     ,))
# }
# fn main() {}
```

The boot check rejects incompatible values, duplicate values and booleans mixed with non-boolean options.

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.options)

### `boolean`

Adds **Yes** and **No**, translated by the request's `values.true` and `values.false` messages.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, ToggleButtons};
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
ToggleButtons::new(Order::gift_wrap).boolean().grouped()
#     ,))
# }
# fn main() {}
```

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.boolean)

### `default`

Sets the create selection, or a list of selections for a list column. Halogen uses it when a create request omits the field. An incompatible default stops boot.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default)

### `default_with`

Computes the create selection from the panel user when the page opens. An incompatible result causes a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default_with)

### `multiple`

Expresses that the buttons select several values. List columns already select and save a list; the method is available only on those columns.

```rust,standalone_crate
# use app::*;
# use halogen::{HasIcon, HasOptions};
# use halogen::form::{Form, ToggleButtons};
# use crate::models::{Customer, Newsletter};
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
ToggleButtons::new(Customer::newsletters)
    .options(Newsletter::options())
    .icons(Newsletter::icons())
    .multiple()
#     ,))
# }
# fn main() {}
```

[`multiple` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.multiple)

## Look

### `colors`

Sets selected-button colors with `(value, Color)` pairs. Unspecified colors use `Color::Primary`. Declare options before supplying colors; an unknown value stops boot.

```rust,standalone_crate
# use app::*;
# use halogen::{HasColor, HasOptions};
# use halogen::form::{Form, ToggleButtons};
# use crate::models::{Order, OrderStatus};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
ToggleButtons::new(Order::status)
    .options(OrderStatus::options())
    .colors(OrderStatus::colors())
#     ,))
# }
# fn main() {}
```

[`colors` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.colors)

### `icons`

Adds icons with `(value, Icon)` pairs, such as an enum's `icons()` from `HasIcon`. Declare the options first.

[`icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.icons)

### `tooltips`

Adds hover and focus text through `(value, text)` pairs. Declare the options first; these tooltips also support icon-only buttons.

[`tooltips` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.tooltips)

### `hidden_button_labels`

Displays icons while retaining labels for screen readers. Every option needs both an icon and a tooltip. Otherwise boot fails with "the option `back_in_stock` of the `newsletters` toggle buttons hides its label, so it needs an icon and a tooltip".

```rust,standalone_crate
# use app::*;
# use halogen::{HasDescription, HasIcon, HasOptions};
# use halogen::form::{Form, ToggleButtons};
# use crate::models::{Customer, Newsletter};
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
ToggleButtons::new(Customer::newsletters)
    .options(Newsletter::options())
    .icons(Newsletter::icons())
    .tooltips(Newsletter::descriptions())
    .hidden_button_labels()
    .multiple()
#     ,))
# }
# fn main() {}
```

[`hidden_button_labels` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.hidden_button_labels)

### `disable_option_when`

Disables matching buttons without removing them. The closure receives the option value as text, and the server rejects a disabled selection.

```rust,standalone_crate
# use app::*;
# use halogen::HasOptions;
# use halogen::form::{Form, ToggleButtons};
# use crate::models::{Order, OrderStatus};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The carrier's tracking marks an order delivered, never the team.
ToggleButtons::new(Order::status)
    .options(OrderStatus::options())
    .disable_option_when(|status: &str| status == "delivered")
#     ,))
# }
# fn main() {}
```

[`disable_option_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.disable_option_when)

## Layout

### `grouped`

Joins adjacent buttons into a segmented control.

[`grouped` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.grouped)

### `columns`

Replaces the wrapping row with a grid. Numeric counts use a 14 rem minimum column width; `Responsive` selects counts by container size. `columns(1)` stacks choices in a narrow aside.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.columns)

### `grid_direction`

Fills across with `GridDirection::Row`, the default, or down with `GridDirection::Column`.

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.grid_direction)

### `size`

Sets `ActionSize::ExtraSmall`, `Small`, `Medium` or `Large`. The default is `Medium`.

```rust,standalone_crate
# use app::*;
# use halogen::HasOptions;
# use halogen::form::{ActionSize, Form, ToggleButtons};
# use crate::models::{Product, ProductStatus};
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
ToggleButtons::new(Product::status)
    .options(ProductStatus::options())
    .size(ActionSize::Large)
    .full_width()
#     ,))
# }
# fn main() {}
```

[`size` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.size)

### `full_width`

Expands the buttons to occupy the available field width.

[`full_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.full_width)

## Testing

Submit the selection with `FormData` and reload the record to verify it. [Test forms](../testing/forms.md) covers the helpers.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, OrderStatus, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_team_moves_an_order_on(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let processing = FormData::new().set(Order::status, OrderStatus::Processing);

    app.halogen()
        .update::<OrderResource>(&order.number, processing)
        .acting_as(&staff)
        .await
        .assert_redirect();
    assert_eq!(Order::find_or_fail(order.id).await?.status, OrderStatus::Processing);
    Ok(())
}
```

## See also

- Reference: [`Radio`](radio.md), the same choice as radio buttons with descriptions
- Reference: [`Toggle`](toggle.md), for one switch
- Reference: [`Select`](select.md), for a long list
- Testing: [Test forms](../testing/forms.md)
- [`ToggleButtons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html)

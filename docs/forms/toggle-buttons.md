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

`ToggleButtons` is a field that picks one option, or several, from a row of buttons, each in its option's color and with its icon.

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

`ProductStatus` derives `HasLabel`, `HasColor`, `HasIcon` and `HasOptions`, so the buttons look as the status's badges look in the list: Draft in gray with a pencil, Active in the success color with a check, Archived in the warning color with an archive box. The field writes the chosen variant's serde name and allows only its options' values.

**Binds to:** any column that a form writes: text, a number, a `bool`, an enum, or an `Option` of one; on a list column, such as `Json<Vec<Newsletter>>`, it picks several.

**Compiles only where its options make sense.** `multiple` exists on a list column, `boolean` on a `bool` column, and `hidden_button_labels` only once `tooltips` has given each button a name to show on hover:

<details>
<summary><code>hidden_button_labels()</code> before <code>tooltips</code></summary>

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

`ToggleButtons` also takes every [field option](field-basics.md), such as `label`, `required`, `helper_text` and `hidden_on`.

## Options and values

### `options`

Sets the options as `(value, label)` pairs, in the order shown. A value serializes to a string, a number or a boolean of the column's type, or of its items' type on a list column. For an enum, pass its `options()` from `#[derive(halogen::HasOptions)]`, which labels each variant by its `HasLabel`.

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

A value the column can't hold, two options with one value, or a boolean mixed with other values stop the panel's boot with a message that names the field.

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.options)

### `boolean`

Offers **Yes** and **No** on a `bool` column, labelled with the panel's messages `values.true` and `values.false` in the request's language.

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

The option a create page starts with chosen, which a create also writes when its input leaves the field out; on a list column, a list of options. A default the column can't hold stops the panel's boot.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default)

### `default_with`

Works the default out when the create page opens, from the user who opens it. The closure takes the panel's user type; a value the column can't hold is a server error when the page opens.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default_with)

### `multiple`

Lets the user press several buttons, which the field writes as a list. Only on a list column, which toggle buttons always fill with a list, so `multiple()` states on the form what the column already says.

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

Colors the buttons of some options while they are chosen, as `(value, Color)` pairs, most often an enum's `colors()` from `#[derive(halogen::HasColor)]`. An option without a color is `Color::Primary`. Set the options first: a pair whose value isn't among them stops the panel's boot.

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

Shows an icon on the buttons of some options, as `(value, Icon)` pairs, most often an enum's `icons()` from `#[derive(halogen::HasIcon)]`. Like `colors`, it follows the options.

[`icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.icons)

### `tooltips`

Shows a tooltip on the buttons of some options, as `(value, text)` pairs. It follows the options, and it is what [`hidden_button_labels`](#hidden_button_labels) needs.

[`tooltips` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.tooltips)

### `hidden_button_labels`

Shows each button's icon alone, with its tooltip on hover and focus. The label still names the button to screen readers. It compiles only after `tooltips`, and every option needs an icon and a tooltip, or the panel fails to boot with "the option `back_in_stock` of the `newsletters` toggle buttons hides its label, so it needs an icon and a tooltip".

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

Shows the buttons of the options for which the closure holds without letting anyone press them, and the server refuses a write that chooses one. The closure gets each option's value as text.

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

Joins the buttons into one segmented control, rather than spacing them apart.

[`grouped` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.grouped)

### `columns`

Lays the buttons out in columns, rather than in a row that wraps. A number keeps each column at least 14 rem wide, so the field's container shows as many as fit; `Responsive` sets the count by container size, as in `Responsive::new(1).at(ContainerSize::Md, 4)`. Shop's order form stacks the statuses in its narrow aside with `columns(1)`.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.columns)

### `grid_direction`

Fills the columns down each column in turn with `GridDirection::Column`, rather than across with the default `GridDirection::Row`.

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.grid_direction)

### `size`

Sizes the buttons as action buttons: `ActionSize::Medium` unless set, as a form's other controls are, or `ExtraSmall`, `Small` and `Large`.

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

Stretches the buttons to fill the field's width.

[`full_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.full_width)

## Testing

Send the chosen value with `FormData` and read the record back. [Test forms](../testing/forms.md) covers the helpers.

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

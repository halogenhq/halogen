---
title: ToggleButtons
description: Choose one or several options through buttons with colors, icons, tooltips and grid or grouped layouts.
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
---

`ToggleButtons` presents choices as buttons, with a pressed state for each selected value.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product's form ending in its status as three joined buttons, Draft, Active and Archived, with Active chosen."}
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

Shop's status enum provides its labels, colors and icons through traits. Saving writes the selected variant's serde value. Server validation rejects values outside the declared options.

**Binds to:** writable scalar and list columns, including nullable variants. A list column permits multiple choices.

**Compiles only on:** lists for `multiple` and booleans for `boolean`. Call `tooltips` before `hidden_button_labels` to expose that method.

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
| [`disabled_options_with`](#disabled_options_with) | `Fn(&str) -> bool` | Shows some buttons without letting anyone press them |
| [`grouped`](#grouped) | | Joins the buttons into one control |
| [`columns`](#columns) | a number, or `Responsive` | Lays the buttons out in columns |
| [`grid_direction`](#grid_direction) | `GridDirection` | Fills the columns across or down |
| [`size`](#size) | `ActionSize` | Sizes the buttons |
| [`full_width`](#full_width) | | Stretches the buttons across the field |

Use shared [field options](field-basics.md) for labels, defaults and access restrictions.

## Options and values



### `options`

`ToggleButtons::options` preserves the order of `(value, label)` pairs. Values must fit the scalar column or list item type. An enum deriving `HasOptions` supplies these pairs through `options()`.

```rust,standalone_crate {preview="A Status field of five buttons, Pending, Processing, Shipped, Delivered and Cancelled, with Shipped chosen."}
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

Boot rejects duplicate or incompatible values and option lists mixing booleans with other value kinds.

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.options)

### `boolean`

`ToggleButtons::boolean` provides **Yes** and **No** through the request's `values.true` and `values.false` translations.

```rust,standalone_crate {preview="A Gift wrap field of joined Yes and No buttons, with Yes chosen for order 10263."}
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

`ToggleButtons::default` selects a Create value, or a list of values for list columns. It also supplies an omitted create value. An incompatible default prevents boot.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default)

### `default_with`

`ToggleButtons::default_with` computes the Create selection from the user opening the page. An incompatible result produces a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default_with)

### `multiple`

`ToggleButtons::multiple` states that the field permits several selections. The method requires a list column, which already selects and stores lists.

```rust,standalone_crate {preview="A Newsletters field of three buttons with icons, New arrivals, Offers and Back in stock, with the first two chosen."}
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

`colors` assigns a selected button’s color with `(value, Color)` pairs. Declare options first; a color for an unknown option stops boot. Choices without a color use `Color::Primary`.

```rust,standalone_crate {preview="Draft, Active and Archived status buttons with Active selected in green."}
# use app::*;
use crate::models::Product;
use crate::models::ProductStatus;
use halogen::form::*;
use halogen::{HasColor, HasOptions};
fn form(form: Form<Product>) -> Form<Product> {
    form.components((ToggleButtons::new(Product::status)
        .options(ProductStatus::options())
        .colors(ProductStatus::colors()),))
}
# fn main() {}
```

[`colors` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.colors)

### `icons`

`ToggleButtons::icons` displays icons from `(value, Icon)` pairs after options are declared. Enums implementing `HasIcon` can provide `icons()`.

```rust,standalone_crate {preview="Draft, Active and Archived status buttons with pencil, circle-check and archive icons."}
# use app::*;
use crate::models::Product;
use crate::models::ProductStatus;
use halogen::form::*;
use halogen::{HasIcon, HasOptions};
fn form(form: Form<Product>) -> Form<Product> {
    form.components((ToggleButtons::new(Product::status)
        .options(ProductStatus::options())
        .icons(ProductStatus::icons()),))
}
# fn main() {}
```

[`icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.icons)

### `tooltips`

`ToggleButtons::tooltips` supplies hover and focus text from `(value, text)` pairs. Set options first. Tooltips also provide descriptions for icon-only buttons.

[`tooltips` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.tooltips)

### `hidden_button_labels`

`ToggleButtons::hidden_button_labels` hides visible labels while preserving screen-reader labels. Each option must have an icon and tooltip. Otherwise boot reports "the option `back_in_stock` of the `newsletters` toggle buttons hides its label, so it needs an icon and a tooltip".

```rust,standalone_crate {preview="A Newsletters field of three icon-only buttons, sparkles, percent badge and package check, with the first two chosen."}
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

### `disabled_options_with`

`ToggleButtons::disabled_options_with` leaves matching buttons visible but disables selection. Its closure receives each value as text. The server rejects disabled choices too.

```rust,standalone_crate {preview="Five Status buttons with Shipped selected and Delivered disabled."}
# use app::*;
# use halogen::HasOptions;
# use halogen::form::{Form, ToggleButtons};
# use crate::models::{Order, OrderStatus};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The carrier's tracking marks an order delivered, never the team.
ToggleButtons::new(Order::status)
    .options(OrderStatus::options())
    .disabled_options_with(|status: &str| status == "delivered")
#     ,))
# }
# fn main() {}
```

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.disabled_options_with)

## Layout



### `grouped`

`ToggleButtons::grouped` connects the buttons into one segmented control.

```rust,standalone_crate {preview="Joined Draft, Active and Archived status buttons with Active selected."}
# use app::*;
use crate::models::Product;
use crate::models::ProductStatus;
use halogen::form::*;
use halogen::{HasIcon, HasOptions};
fn form(form: Form<Product>) -> Form<Product> {
    form.components((ToggleButtons::new(Product::status)
        .options(ProductStatus::options())
        .grouped(),))
}
# fn main() {}
```

[`grouped` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.grouped)

### `columns`

`columns` lays out the options in a grid. Numeric counts adapt to retain at least 14 rem per column; `Responsive` chooses explicit [container sizes](../layouts/compose.md).

```rust,standalone_crate {preview="Five Status buttons in two columns filled across, with Shipped selected."}
# use app::*;
use crate::models::Order;
use crate::models::OrderStatus;
use halogen::HasOptions;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((ToggleButtons::new(Order::status)
        .options(OrderStatus::options())
        .columns(2),))
}
# fn main() {}
```

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.columns)

### `grid_direction`

`grid_direction` chooses how options fill the columns. `GridDirection::Row` fills across by default; `GridDirection::Column` fills down.

```rust,standalone_crate {preview="Five Status buttons filling down two columns, with Shipped selected."}
# use app::*;
use crate::models::Order;
use crate::models::OrderStatus;
use halogen::HasOptions;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((ToggleButtons::new(Order::status)
        .options(OrderStatus::options())
        .columns(2)
        .grid_direction(GridDirection::Column),))
}
# fn main() {}
```

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.grid_direction)

### `size`

`ToggleButtons::size` accepts `ActionSize::ExtraSmall`, `Small`, `Medium` or `Large`, with `Medium` as the default.

```rust,standalone_crate {preview="Three large Status buttons, Draft, Active and Archived, stretched across the form, with Active chosen."}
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

`ToggleButtons::full_width` stretches the buttons to fill the field's available width.

```rust,standalone_crate {preview="Draft, Active and Archived buttons stretched across the Status field, with Active selected."}
# use app::*;
use crate::models::Product;
use crate::models::ProductStatus;
use halogen::form::*;
use halogen::{HasIcon, HasOptions};
fn form(form: Form<Product>) -> Form<Product> {
    form.components((ToggleButtons::new(Product::status)
        .options(ProductStatus::options())
        .full_width(),))
}
# fn main() {}
```

[`full_width` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.full_width)

## Testing

Submit a selected value with `FormData`, then reload the record to check it was stored. The [form testing guide](../testing/forms.md) describes the helpers.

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

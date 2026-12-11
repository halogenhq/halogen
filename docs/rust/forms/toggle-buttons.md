---
title: ToggleButtons
description: ToggleButtons presents single or multiple choices as buttons with selected states.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: ToggleButtons
---

`ToggleButtons` presents single or multiple choices as buttons with selected states.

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

**Binds to:** scalar and list columns, including nullable variants.

**Compiles only on:** lists for `multiple` and booleans for `boolean`. Icon-only labels require the tooltips typestate. Option values must fit the column; duplicate or mixed boolean and non-boolean option kinds stop boot.

<details>
<summary>Compiler rejection</summary>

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Supply ordered `(value, label)` pairs. |
| [Boolean choices](#boolean) | `boolean` | — | Offer Yes and No from the request’s `values.true` and `values.false` catalog keys. |
| [Initial value](#default) | `default` | A value compatible with the column | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |
| [Multiple selection](#multiple) | `multiple` | — | State the intent to select several values. |
| [Selected colors](#colors) | `colors` | `(value, Color)` pairs | Assign semantic `Color` values to selected buttons. |
| [Option icons](#icons) | `icons` | `(value, Icon)` pairs | Draw icons for matching option values. |
| [Button descriptions](#tooltips) | `tooltips` | `(value, text)` pairs | Supply hover and focus text for option buttons. |
| [Icon-only buttons](#hidden_button_labels) | `hidden_button_labels` |  | Hide visible labels while retaining accessible labels. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Leave matching choices visible but disabled. |
| [Joined buttons](#grouped) | `grouped` | — | Join the choices into a segmented control instead of spacing individual buttons apart. |
| [Option columns](#columns) | `columns` | a number, or `Responsive` | Arrange choices in fixed or responsive columns. |
| [Column filling order](#grid_direction) | `grid_direction` | `GridDirection` | Fill across rows with `GridDirection::Row` or down columns with `GridDirection::Column`. |
| [Button size](#size) | `size` | `ActionSize` | Select `ActionSize::ExtraSmall`, `Small`, `Medium` or `Large`. |
| [Full-width choices](#full_width) | `full_width` | — | Stretch the option buttons across the space available to the field. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Options and values

Choose one option source. Option labels describe choices; the submitted values must decode into the column or list item type.

### Declared choices [#options-1]

Supply ordered `(value, label)` pairs. Values must fit the column or list item type. Duplicate values, incompatible values and repeated sources stop boot.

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

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.options)

### Boolean choices [#boolean]

Offer Yes and No from the request’s `values.true` and `values.false` catalog keys. The column must satisfy the boolean bound.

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

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default)

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.default_with)

### Multiple selection [#multiple]

State the intent to select several values. The method requires a list column, which already stores selections as a list.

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

These options change the control’s presentation. They do not change the value stored by the model.

### Selected colors [#colors]

Assign semantic `Color` values to selected buttons. Declare options first; unspecified colors use `Color::Primary`.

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

### Option icons [#icons]

Draw icons for matching option values. Declare the options first; an unknown value stops boot.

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

### Button descriptions [#tooltips]

Supply hover and focus text for option buttons. These descriptions also explain icon-only buttons.

[`tooltips` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.ToggleButtons.html#method.tooltips)

### Icon-only buttons [#hidden_button_labels]

Hide visible labels while retaining accessible labels. Call `tooltips` first; every option needs both an icon and a tooltip or boot fails.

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

### Unavailable choices [#disabled_options_with]

Leave matching choices visible but disabled. The `Fn(&str) -> bool` predicate receives serialized option values; the server rejects those choices too.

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

Choose the arrangement for the space the field occupies. Responsive values follow container width.

### Joined buttons [#grouped]

Join the choices into a segmented control instead of spacing individual buttons apart.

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

### Option columns [#columns]

Arrange choices in fixed or responsive columns. Numeric counts adapt to leave at least 14 rem per column; `Responsive` uses container thresholds.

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

### Column filling order [#grid_direction]

Fill across rows with `GridDirection::Row` or down columns with `GridDirection::Column`.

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

### Button size [#size]

Select `ActionSize::ExtraSmall`, `Small`, `Medium` or `Large`. The default is `Medium`.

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

### Full-width choices [#full_width]

Stretch the option buttons across the space available to the field.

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

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)

---
title: Radio
description: Choose one value from visible radio options, with descriptions, disabled choices and column layouts.
type: reference
related:
  - forms/select
  - forms/toggle-buttons
  - forms/checkbox-list
  - forms/field-basics
  - testing/forms
prerequisites:
  - forms
filament: Radio
---

`Radio` displays all its options together so users can choose one without opening a list.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order's form ending in three shipping methods, Standard, Express and Pickup, each with its delivery time, and Express chosen."}
# use app::*;
use halogen::form::{DateTimePicker, Form, Radio, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::HasDescription;

use crate::models::{Customer, Order, OrderPolicy, ShippingMethod};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().max_length(20).unique(),
            Select::relationship(Order::customer_id, Customer::name).required(),
            TextInput::new(Order::total).prefix("$").required().min_value(0.0),
            TextInput::new(Order::shipping_country).required().max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
            Radio::new(Order::shipping_method)
                .enum_options()
                .descriptions(ShippingMethod::descriptions())
                .default(ShippingMethod::Standard),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

The shipping method is stored under its serde name, such as `"express"`. Server validation rejects choices outside the declared options. Choose [`Select`](select.md) when the list would occupy too much form space.

**Binds to:** writable scalar columns for text, numbers, booleans and enums, including nullable variants.

**Compiles only on:** boolean columns when using `boolean`, and column types implementing `HasOptions` when using `enum_options`.

<details>
<summary>Boolean options on a non-boolean column</summary>

```text
error[E0277]: a boolean component can't show a column of type `OrderStatus`
   --> src/admin/resources/orders.rs:6:35
    |
  6 |         Radio::new(Order::status).boolean(),
    |                                   ^^^^^^^ this column isn't `bool`
    |
    = help: the trait `halogen::Boolean` is not implemented for `OrderStatus`
    = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

Binding a list stops boot with "the `newsletters` radio chooses one value, but its column holds a list: use a multiple select".

## Options

| Method | Takes | Does |
|---|---|---|
| [`options`](#options-1) | `(value, label)` pairs | Sets the options, in order |
| [`enum_options`](#enum_options) | | Offers every variant of the column's enum |
| [`boolean`](#boolean) | | Offers **Yes** and **No** on a `bool` column |
| [`default`](#default), [`default_with`](#default_with) | a value, or `Fn(&User) -> value` | The option a create form starts with |
| [`descriptions`](#descriptions) | `(value, text)` pairs | A line of text under an option's label |
| [`disabled_options_with`](#disabled_options_with) | `Fn(&str) -> bool` | Shows some options without letting anyone choose them |
| [`inline`](#inline) | | Sets the options in a row |
| [`columns`](#columns) | a number, or `Responsive` | Lays the options out in columns |
| [`grid_direction`](#grid_direction) | `GridDirection` | Fills the columns across or down |

Use the shared [field options](field-basics.md) for labels, helper text and field access.

## Options and values



### `options`

`Radio::options` accepts `(value, label)` pairs and preserves their order. Values must serialize as strings, numbers or booleans compatible with the column.

```rust,standalone_crate {preview="A Shipping method radio with two options, ‘Standard, free over $50’ and ‘Express, $12’, and Express chosen."}
# use app::*;
# use halogen::form::{Form, Radio};
# use crate::models::{Order, ShippingMethod};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Radio::new(Order::shipping_method).options([
    (ShippingMethod::Standard, "Standard, free over $50"),
    (ShippingMethod::Express, "Express, $12"),
])
#     ,))
# }
# fn main() {}
```

Boot rejects incompatible or duplicate values, boolean values mixed with other kinds, and repeated option declarations. Each error names the field.

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.options)

### `enum_options`

`Radio::enum_options` reads variants in declaration order and labels them through `HasLabel`. The enum must derive `halogen::HasLabel` and `halogen::HasOptions`.

```rust,standalone_crate {preview="Standard, Express and Pickup radio options with Express selected."}
# use app::*;
# use halogen::form::{Form, Radio};
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Radio::new(Order::shipping_method).enum_options()
#     ,))
# }
# fn main() {}
```

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.enum_options)

### `boolean`

`Radio::boolean` offers **Yes** and **No** using the request's `values.true` and `values.false` translations. To choose other labels, pass `(true, label)` and `(false, label)` to `options`.

```rust,standalone_crate {preview="A Gift wrap radio with Yes and No in one row, and Yes chosen for order 10263."}
# use app::*;
# use halogen::form::{Form, Radio};
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Radio::new(Order::gift_wrap).boolean().label("Gift wrap").inline()
#     ,))
# }
# fn main() {}
```

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.boolean)

### `default`

`Radio::default` checks an option on Create and supplies its value when the create request omits the field. Boot rejects a value the column cannot hold.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.default)

### `default_with`

`Radio::default_with` derives the create default from the user opening the page. Returning a value incompatible with the column produces a server error.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Radio};
# use crate::models::{Order, ShippingMethod, User};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The staff take phone orders at the counter, where most customers collect them.
Radio::new(Order::shipping_method)
    .enum_options()
    .default_with(|user: &User| match user.is_admin() {
        true => ShippingMethod::Standard,
        false => ShippingMethod::Pickup,
    })
#     ,))
# }
# fn main() {}
```

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.default_with)

## Describing and disabling options



### `descriptions`

`Radio::descriptions` places explanatory text below labels. After declaring options, pass matching `(value, text)` pairs or `HasDescription`'s enum `descriptions()`. Boot rejects descriptions for unknown options.

```rust,standalone_crate {preview="Shipping method options with delivery descriptions, and Express selected."}
# use app::*;
# use halogen::HasDescription;
# use halogen::form::{Form, Radio};
# use crate::models::{Order, ShippingMethod};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Radio::new(Order::shipping_method)
    .enum_options()
    .descriptions(ShippingMethod::descriptions())
#     ,))
# }
# fn main() {}
```

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.descriptions)

### `disabled_options_with`

`Radio::disabled_options_with` leaves matching choices visible but disables them. Its closure receives string values, including `"true"` and `"false"` for booleans. A disabled choice submitted directly receives `422`.

```rust,standalone_crate {preview="A Shipping method radio of Standard, Express and Pickup, with Express chosen and Pickup greyed out."}
# use app::*;
# use halogen::form::{Form, Radio};
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The counter is closed while the shop moves, so no order is collected.
Radio::new(Order::shipping_method)
    .enum_options()
    .disabled_options_with(|method: &str| method == "pickup")
#     ,))
# }
# fn main() {}
```

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.disabled_options_with)

## Layout



### `inline`

`inline` puts the choices in a wrapping row instead of a vertical list:

```rust,standalone_crate {preview="Standard, Express and Pickup radio choices in a row, with Express selected."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Radio::new(Order::shipping_method).enum_options().inline(),))
}
# fn main() {}
```

[`inline` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.inline)

### `columns`

`columns` lays out the options in a grid. Numeric counts adapt to retain at least 14 rem per column; `Responsive` chooses explicit [container sizes](../layouts/compose.md).

```rust,standalone_crate {preview="Five Status radio choices in two columns filled across, with Shipped selected."}
# use app::*;
use crate::models::Order;
use crate::models::OrderStatus;
use halogen::HasOptions;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Radio::new(Order::status)
        .options(OrderStatus::options())
        .columns(2),))
}
# fn main() {}
```

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.columns)

### `grid_direction`

`grid_direction` chooses how options fill the columns. `GridDirection::Row` fills across by default; `GridDirection::Column` fills down.

```rust,standalone_crate {preview="Five Status radio choices filling down two columns, with Shipped selected."}
# use app::*;
use crate::models::Order;
use crate::models::OrderStatus;
use halogen::HasOptions;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Radio::new(Order::status)
        .options(OrderStatus::options())
        .columns(2)
        .grid_direction(GridDirection::Column),))
}
# fn main() {}
```

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.grid_direction)

## Testing

Use `update_raw` to submit a value outside the options, then assert the field error. The [form testing guide](../testing/forms.md) explains raw submissions.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, ShippingMethod, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn orders_ship_by_the_shops_methods(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    app.halogen()
        .update_raw::<OrderResource>(&order.number, json!({ "shipping_method": "drone" }))
        .acting_as(&staff)
        .submitted_from(&app.halogen().edit_url::<OrderResource>(&order.number))
        .await
        .assert_redirect_back_with_errors(&["shipping_method"]);
    let order = Order::find_or_fail(order.id).await?;
    assert_eq!(order.shipping_method, ShippingMethod::Standard);
    Ok(())
}
```

## See also

- Reference: [`ToggleButtons`](toggle-buttons.md), the same choice as buttons with colors and icons
- Reference: [`Select`](select.md), for a long list
- Reference: [`CheckboxList`](checkbox-list.md), for several values
- Testing: [Test forms](../testing/forms.md)
- [`Radio` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html)

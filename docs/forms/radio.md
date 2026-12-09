---
title: Radio
description: A field that picks one value from a few options shown as radio buttons, each with an optional line of explanation.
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
preview: An order's form ending in three shipping methods, Standard, Express and Pickup, each with its delivery time, and Express chosen.
---

`Radio` presents a single choice as a set of radio buttons.

![An order's shipping method as three radio buttons, Standard, Express and Pickup, each with its delivery time under its label](/previews/forms/radio.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

A shipping method saves its serde value, such as `"express"`. The server rejects values outside the configured options. Use a [`Select`](select.md) when displaying every choice would take too much space.

**Binds to:** writable scalar columns, including nullable text, numbers, booleans and enums.

**Compiles only on:** a boolean column for `boolean`, or a type implementing `HasOptions` for `enum_options`.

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

A list column fails the boot check with "the `newsletters` radio chooses one value, but its column holds a list: use a multiple select".

## Options

| Method | Takes | Does |
|---|---|---|
| [`options`](#options-1) | `(value, label)` pairs | Sets the options, in order |
| [`enum_options`](#enum_options) | | Offers every variant of the column's enum |
| [`boolean`](#boolean) | | Offers **Yes** and **No** on a `bool` column |
| [`default`](#default), [`default_with`](#default_with) | a value, or `Fn(&User) -> value` | The option a create form starts with |
| [`descriptions`](#descriptions) | `(value, text)` pairs | A line of text under an option's label |
| [`disable_option_when`](#disable_option_when) | `Fn(&str) -> bool` | Shows some options without letting anyone choose them |
| [`inline`](#inline) | | Sets the options in a row |
| [`columns`](#columns) | a number, or `Responsive` | Lays the options out in columns |
| [`grid_direction`](#grid_direction) | `GridDirection` | Fills the columns across or down |

`Radio` also takes every [field option](field-basics.md).

## Options and values

### `options`

Supplies `(value, label)` pairs in display order. Each value must serialize to a string, number or boolean that the column can hold.

```rust,standalone_crate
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

Invalid values, duplicate values, mixed boolean and non-boolean options, or a second options declaration stop boot. The error identifies the field.

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.options)

### `enum_options`

Lists variants in declaration order, using their `HasLabel` labels. Derive both `halogen::HasLabel` and `halogen::HasOptions` on the enum.

```rust,standalone_crate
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

Supplies **Yes** and **No**, translated through the request's `values.true` and `values.false` messages. For other labels, provide `(true, label)` and `(false, label)` with `options`.

```rust,standalone_crate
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

Selects a create default and supplies it when a create request omits the field. A value incompatible with the column stops boot.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.default)

### `default_with`

Computes that default from the panel user when the create page opens. An incompatible result causes a server error.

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

Adds text beneath option labels. Declare the options first, then supply matching `(value, text)` pairs or the enum's `descriptions()` from `HasDescription`. A description for an unknown option stops boot.

```rust,standalone_crate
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

### `disable_option_when`

Keeps matching options visible but unavailable. The closure receives each option's string value, including `"true"` or `"false"` for booleans. Submitting a disabled option returns `422`.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Radio};
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The counter is closed while the shop moves, so no order is collected.
Radio::new(Order::shipping_method)
    .enum_options()
    .disable_option_when(|method: &str| method == "pickup")
#     ,))
# }
# fn main() {}
```

[`disable_option_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.disable_option_when)

## Layout

### `inline`

Arranges the buttons horizontally instead of stacking them.

[`inline` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.inline)

### `columns`

Lays out choices in columns. A numeric count gives columns a 14 rem minimum and reduces the count to fit. `Responsive::new(1).at(ContainerSize::Md, 3)` chooses counts by container size; [Lay out a form](layout.md) explains those sizes.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.columns)

### `grid_direction`

Chooses how options fill the grid. `GridDirection::Row` fills across; `GridDirection::Column` fills down.

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.grid_direction)

## Testing

Submit an unlisted value with `update_raw` and assert its field error. [Test forms](../testing/forms.md) explains raw requests.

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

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

`Radio` is a field that picks one value from a few options, all shown at once as radio buttons.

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

The radio writes the chosen option's value: `"express"` for `ShippingMethod::Express`, the variant's serde name. It allows only its options' values, so the server refuses any other with the field's error. A radio shows every option at once, which suits two to five of them; for more, a [`Select`](select.md) takes less room.

**Binds to:** any column that a form writes and that holds one value: text, a number, a `bool`, an enum, or an `Option` of one.

**Boot check.** A radio on a list column stops the panel's boot with "the `newsletters` radio chooses one value, but its column holds a list: use a multiple select".

**Compiles only where its options make sense.** `boolean` exists on a `bool` column alone, and `enum_options` on a column of a type that implements `HasOptions`:

<details>
<summary><code>boolean()</code> on a column that isn't a <code>bool</code></summary>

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

`Radio` also takes every [field option](field-basics.md), such as `label`, `required`, `helper_text` and `hidden_on`.

## Options and values

### `options`

Sets the options as `(value, label)` pairs, in the order shown. A value serializes to a string, a number or a boolean of the column's type.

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

A value the column can't hold, two options with one value, or a boolean mixed with other values stop the panel's boot with a message that names the radio. So does setting the options twice.

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.options)

### `enum_options`

Offers every variant of the column's enum, in declaration order, labelled by its `HasLabel`. The enum derives `halogen::HasLabel` and `halogen::HasOptions`.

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

Offers **Yes** and **No** on a `bool` column, labelled with the panel's messages `values.true` and `values.false` in the request's language. For words of your own, write `options([(true, "…"), (false, "…")])`.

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

The option a create page starts with chosen, which a create also writes when its input leaves the field out. A default the column can't hold stops the panel's boot.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.default)

### `default_with`

Works the default out when the create page opens, from the user who opens it. The closure takes the panel's user type; a value the column can't hold is a server error when the page opens.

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

Sets a line of text under the labels of some options, as `(value, text)` pairs, most often an enum's `descriptions()` from `#[derive(halogen::HasDescription)]`. Set the options first: a pair whose value isn't among them stops the panel's boot.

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

Shows the options for which the closure holds without letting anyone choose them, and the server refuses a write that chooses one with a `422`. The closure gets each option's value as text: `"true"` and `"false"` on a `boolean` radio.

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

Sets the options side by side in a row, rather than one under the other.

[`inline` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.inline)

### `columns`

Lays the options out in columns, filled row by row. A number keeps each column at least 14 rem wide, so the field's container shows as many as fit and a narrow container shows one; `Responsive` sets the count by container size, as in `Responsive::new(1).at(ContainerSize::Md, 3)`. [Lay out a form](layout.md) explains container sizes.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.columns)

### `grid_direction`

Fills the columns down each column in turn with `GridDirection::Column`, rather than across with the default `GridDirection::Row`.

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.grid_direction)

## Testing

A value outside the options never reaches the column. Send it with `update_raw`, which posts any JSON, and assert the field's error. [Test forms](../testing/forms.md) covers the helpers.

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

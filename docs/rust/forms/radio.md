---
title: Radio
description: Radio presents a single choice as a visible group of labelled options.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Radio
---

`Radio` presents a single choice as a visible group of labelled options.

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

**Binds to:** scalar text, number, enum and boolean columns, including nullable variants.

**Compiles only on:** boolean columns for `boolean` and `HasOptions` values for enum choices. A list column is rejected at boot: “the `newsletters` radio chooses one value, but its column holds a list: use a multiple select”.

<details>
<summary>Compiler rejection</summary>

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Supply ordered `(value, label)` pairs. |
| [Enum choices](#enum_options) | `enum_options` | — | Use the column enum’s `HasOptions` values and `HasLabel` labels in declaration order. |
| [Boolean choices](#boolean) | `boolean` | — | Offer Yes and No from the request’s `values.true` and `values.false` catalog keys. |
| [Initial value](#default) | `default` | A value compatible with the column | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs | Place supporting text beneath matching option labels. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Leave matching choices visible but disabled. |
| [Choices in a row](#inline) | `inline` |  | Place choices beside one another in a wrapping row instead of stacking them vertically. |
| [Option columns](#columns) | `columns` | a number, or `Responsive` | Arrange choices in fixed or responsive columns. |
| [Column filling order](#grid_direction) | `grid_direction` | `GridDirection` | Fill across rows with `GridDirection::Row` or down columns with `GridDirection::Column`. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Options and values

Choose one option source. Option labels describe choices; the submitted values must decode into the column or list item type.

### Declared choices [#options-1]

Supply ordered `(value, label)` pairs. Values must fit the column or list item type. Duplicate values, incompatible values and repeated sources stop boot.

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

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.options)

### Enum choices [#enum_options]

Use the column enum’s `HasOptions` values and `HasLabel` labels in declaration order. Stored values follow serde names.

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

### Boolean choices [#boolean]

Offer Yes and No from the request’s `values.true` and `values.false` catalog keys. The column must satisfy the boolean bound.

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

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Radio.html#method.default)

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Supporting descriptions explain a choice. Disabled choices remain visible and fail server validation if submitted.

### Option descriptions [#descriptions]

Place supporting text beneath matching option labels. Declare options first; descriptions for unknown values stop boot.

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

### Unavailable choices [#disabled_options_with]

Leave matching choices visible but disabled. The `Fn(&str) -> bool` predicate receives serialized option values; the server rejects those choices too.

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

Choose the arrangement for the space the field occupies. Responsive values follow container width.

### Choices in a row [#inline]

Place choices beside one another in a wrapping row instead of stacking them vertically.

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

### Option columns [#columns]

Arrange choices in fixed or responsive columns. Numeric counts adapt to leave at least 14 rem per column; `Responsive` uses container thresholds.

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

### Column filling order [#grid_direction]

Fill across rows with `GridDirection::Row` or down columns with `GridDirection::Column`.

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

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)

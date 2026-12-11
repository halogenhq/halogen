---
title: Slider
description: Select a number or numeric range along a track with bounds enforced by the server.
type: reference
related:
  - forms/text-input
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms
filament: Slider
---

`Slider` lets the user move one thumb to select a number, or two thumbs to select a numeric range.

## Usage

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A customer's form with a Discount slider set to 10 on a track from 0 to 30."}
# use app::*;
use halogen::form::{Form, Slider, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
            Slider::new(Customer::discount)
                .max_value(30)
                .step(5)
                .helper_text("Percent off every order the customer places."),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

The label shows the selected value beside it. Arrow keys move by one step, and Page Up or Page Down by ten steps. Home and End move to the track's bounds.

**Binds to:** integer, `f32`, `f64` and `Decimal` columns, including nullable variants. For ranges, use `Json<[T; 2]>` or its nullable variant.

**Compiles only on:** supported numeric columns or numeric pairs.

<details>
<summary>A slider bound to a text column</summary>

```text
error[E0277]: a slider can't write a column of type `String`
  --> src/admin/resources/customers.rs:6:9
   |
 6 |         Slider::new(Customer::country),
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column is neither a number nor a pair of numbers
   |
   = help: the trait `SliderValue` is not implemented for `String`
   = note: `Slider` takes an integer, `f32`, `f64` or `Decimal` column, a `Json<[T; 2]>` of one for a range, or an `Option` of either
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`min_value`](#min_value), [`max_value`](#max_value) | the column's number | The bounds of the track |
| [`step`](#step) | the column's number | How far each move carries the thumb |

Configure labels, defaults and access through the shared [field options](field-basics.md).

## Bounds

### `min_value`

`Slider::min_value` sets the track's lower bound, defaulting to 0. Supply the column's numeric type, such as `1` for `i32` or `0.5` for `f64`; decimal columns take `f64` bounds.

[`min_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html#method.min_value)

### `max_value`

`Slider::max_value` sets the track's upper bound, defaulting to 100. Server validation enforces both ends. The discount example reports "The discount field must be between 0 and 30." for an out-of-bounds value.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Slider};
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
Slider::new(Customer::discount).min_value(0).max_value(30)
#     ,))
# }
# fn main() {}
```

[`max_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html#method.max_value)

### `step`

`Slider::step` spaces selectable positions relative to the lower bound. With a lower bound of 0 and a step of 5, positions are 0, 5, 10 and so on. The server enforces bounds but accepts values between steps.

[`step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html#method.step)

## Ranges

A `Json<[T; 2]>` column displays two thumbs and stores their values as an array, such as `[10, 40]`. Each thumb has an accessible name identifying the low or high end.

```rust,standalone_crate {preview="A Stock levels range slider with two thumbs at 10 and 60 on a track from 0 to 200."}
# use app::*;
# use halogen::form::{Form, Slider};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
// The warehouse reorders below the low end, up to the high end.
Slider::new(Product::stock_levels).max_value(200).step(10)
#     ,))
# }
# fn main() {}
```

An end outside the bounds produces "The stock levels field must be a range within 0 and 200." Reversed ends produce "The stock levels field's low end must not be above its high end."

For an empty nullable range, the thumbs appear at the lower and upper bounds until the user moves one.

## Testing

Submit an out-of-bounds number with `FormData` and assert its field error. The [form testing guide](../testing/forms.md) describes these assertions.

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn discounts_stop_at_thirty_percent(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let half_off = FormData::new().set(Customer::discount, 50);

    app.halogen()
        .update::<CustomerResource>(customer.id, half_off)
        .acting_as(&staff)
        .submitted_from(&app.halogen().edit_url::<CustomerResource>(customer.id))
        .await
        .assert_redirect_back_with_errors(&["discount"]);
    assert_eq!(Customer::find_or_fail(customer.id).await?.discount, 0);
    Ok(())
}
```

## See also

- Reference: [`TextInput`](text-input.md), whose `min_value` and `max_value` bound a typed number
- Reference: [Field basics](field-basics.md)
- How-to: [Validate input](validation.md)
- Testing: [Test forms](../testing/forms.md)
- [`Slider` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html)

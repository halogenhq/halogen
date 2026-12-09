---
title: Slider
description: A field that picks a number, or a range of two, by moving a thumb along a track between bounds that the server enforces.
type: reference
related:
  - forms/text-input
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms
filament: Slider
preview: A customer's form with a Discount slider set to 10 on a track from 0 to 30.
---

`Slider` selects a number along a track, or a pair of numbers with two thumbs.

![A customer's "Discount" slider at 10 on a track from 0 to 30, with the value shown beside the label](/previews/forms/slider.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

The current value appears beside the label. Arrow keys move one step; Page Up and Page Down move ten. Home and End move to the bounds.

**Binds to:** integer, `f32`, `f64` and `Decimal` columns, including nullable columns. A range binds to `Json<[T; 2]>` or its `Option` equivalent.

**Compiles only on:** numbers or pairs of numbers.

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

`Slider` also takes every [field option](field-basics.md).

## Bounds

### `min_value`

Sets the lower bound, which defaults to 0. Use the column's number type, such as `1` for `i32` or `0.5` for `f64`. Decimal bounds use `f64`.

[`min_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html#method.min_value)

### `max_value`

Sets the upper bound, which defaults to 100. Both bounds apply on the server. This discount field rejects values outside its track with "The discount field must be between 0 and 30."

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

Sets the distance between positions, measured from the lower bound. A step of 5 offers 0, 5, 10 and so on. The server checks bounds but permits values between steps.

[`step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html#method.step)

## Ranges

Binding to `Json<[T; 2]>` produces two thumbs and stores a JSON array such as `[10, 40]`. Screen readers distinguish the low and high ends.

```rust,standalone_crate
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

The server rejects an out-of-bounds end with "The stock levels field must be a range within 0 and 200." Reversed ends produce "The stock levels field's low end must not be above its high end."

A nullable range displays its thumbs at the bounds until the user selects a value.

## Testing

Send an out-of-bounds value with `FormData` and assert the validation error. [Test forms](../testing/forms.md) explains the helpers.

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

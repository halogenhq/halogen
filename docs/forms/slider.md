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

`Slider` is a field that picks a number by moving a thumb along a track, or a range of two numbers with two thumbs.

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

The thumb moves from `min_value` to `max_value`, 0 and 100 unless set, and the value shows beside the label. The arrow keys move the thumb one step, Page Up and Page Down ten steps, and Home and End to the bounds. The server refuses a value out of bounds with "The discount field must be between 0 and 30."

**Binds to:** an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; for a range, a `Json<[T; 2]>` of one of those, or an `Option` of it.

**Compiles only on a number column or a pair of numbers:**

<details>
<summary><code>Slider::new</code> on a text column</summary>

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

`Slider` also takes every [field option](field-basics.md), such as `label`, `required`, `helper_text` and `hidden_on`.

## Bounds

### `min_value`

The lowest value, 0 unless set, which the server requires too. It is written in the column's own number type: `min_value(1)` on an `i32` column, `min_value(0.5)` on an `f64` one. A `Decimal` column takes its bounds as `f64`.

[`min_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html#method.min_value)

### `max_value`

The highest value, 100 unless set, which the server requires too.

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

How far each move carries the thumb, counted from the lowest value, such as `5` for 0, 5, 10 and so on. Only the slider keeps to it: the server checks the bounds, not the step, so a value sent by hand between steps is saved.

[`step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html#method.step)

## Ranges

On a `Json<[T; 2]>` column, the slider picks a range. It has one thumb for the low end and one for the high end, which screen readers announce as the field's low and high ends, and it writes the pair as a JSON array, as `[10, 40]`.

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

The server refuses a pair with an end out of bounds: "The stock levels field must be a range within 0 and 200." It refuses a pair whose low end lies above its high end too: "The stock levels field's low end must not be above its high end." On a nullable column, an empty value shows the thumbs at the bounds until the user moves one.

## Testing

Send a number with `FormData` and assert the field's error when it falls outside the bounds. [Test forms](../testing/forms.md) covers the helpers.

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

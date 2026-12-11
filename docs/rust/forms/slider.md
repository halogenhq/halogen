---
title: Slider
description: Slider selects a number or an ordered pair of numbers along a bounded track.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Slider
---

`Slider` selects a number or an ordered pair of numbers along a bounded track.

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

**Binds to:** integers, `f32`, `f64`, `Decimal`, numeric `Json<[T; 2]>` ranges and nullable equivalents.

**Compiles only on:** `SliderValue` columns. The track defaults to 0–100. Arrow keys move one step; Home and End reach the bounds. Server validation checks bounds and range order.

<details>
<summary>Compiler rejection</summary>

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Minimum value](#min_value) | `min_value` | the column's number | Set an inclusive lower numeric bound, checked by the server as well as the control. |
| [Maximum value](#max_value) | `max_value` | the column's number | Set an inclusive upper numeric bound, checked by the server as well as the control. |
| [Movement increment](#step) | `step` | the column's number | Set the amount added by a control movement. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Bounds

The server checks these limits when saving. Browser controls guide selection within the same limits.

### Minimum value [#min_value]

Set an inclusive lower numeric bound, checked by the server as well as the control.

[`min_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html#method.min_value)

### Maximum value [#max_value]

Set an inclusive upper numeric bound, checked by the server as well as the control.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Movement increment [#step]

Set the amount added by a control movement. This is a browser affordance; use a validation rule to require multiples on the server.

[`step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Slider.html#method.step)

## Ranges

A numeric pair displays low and high thumbs and stores a JSON array. The server rejects an end outside the bounds or a low end above the high end. An empty nullable range displays thumbs at both bounds until the user moves one.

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

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)

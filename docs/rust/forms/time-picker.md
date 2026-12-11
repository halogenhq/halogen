---
title: TimePicker
description: TimePicker edits a time of day without a date or time-zone conversion.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: TimePicker
---

`TimePicker` edits a time of day without a date or time-zone conversion.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order's form ending in a Deliver after time picker set to 18:30."}
# use app::*;
use halogen::form::{DateTimePicker, Form, Select, TextInput, TimePicker};
use halogen::table::{Table, TextColumn};
use laravel::time::civil;

use crate::models::{Customer, Order, OrderPolicy};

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
            // Couriers deliver from 8 am to 8 pm, on the half hour.
            TimePicker::new(Order::deliver_after)
                .min_time(civil::time(8, 0, 0, 0))
                .max_time(civil::time(20, 0, 0, 0))
                .minutes_step(30)
                .helper_text("When the customer is home to take the parcel."),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

**Binds to:** `civil::Time` and `Option<civil::Time>`.

**Compiles only on:** `Time` columns. The field submits an ISO time of day. Nullable fields can clear to `null`; hours and minutes remain civil time rather than an instant. Bounds and minute increments are enforced on save.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a time picker can't edit a column of type `jiff::timestamp::Timestamp`
   --> src/admin/resources/orders.rs:6:25
    |
  6 |         TimePicker::new(Order::placed_at),
    |         --------------- ^^^^^^^^^^^^^^^^ this column isn't a `civil::Time`
    |         |
    |         required by a bound introduced by this call
    |
    = help: the trait `Time` is not implemented for `jiff::timestamp::Timestamp`
    = note: `TimePicker` takes a `civil::Time` or `Option<civil::Time>` column; use `DateTimePicker` for `Timestamp` and `civil::Date`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | `default` | `civil::Time` | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |
| [Hours and minutes](#without_seconds) | `without_seconds` | — | Omit seconds from entry and write whole minutes. |
| [Visible seconds](#seconds) | `seconds` | — | Show seconds, overriding a panel default that omits them. |
| [Earliest time](#min_time) | `min_time` | `civil::Time` | Reject a `civil::Time` earlier than the bound. |
| [Latest time](#max_time) | `max_time` | `civil::Time` | Reject a `civil::Time` later than the bound. |
| [Minute increments](#minutes_step) | `minutes_step` | `u8` | Require a minute divisible by a step from 1 to 59. |
| [Browser-native input](#native) | `native` | — | Use the browser’s own date or time input. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Values

Create uses defaults; Edit loads the stored value. A default supplies an omitted create value only when the field is writable.

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{Form, TimePicker};
# use laravel::time::civil;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
TimePicker::new(Order::deliver_after).default(civil::time(17, 0, 0, 0))
#     ,))
# }
# fn main() {}
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.default)

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.default_with)

### Hours and minutes [#without_seconds]

Omit seconds from entry and write whole minutes. This overrides the panel’s seconds default for the field.

```rust,standalone_crate {preview="A Deliver after picker holding 06:30 PM, with hour, minute and AM or PM segments and no seconds."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((TimePicker::new(Order::deliver_after).without_seconds(),))
}
# fn main() {}
```

[`without_seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.without_seconds)

### Visible seconds [#seconds]

Show seconds, overriding a panel default that omits them. Seconds appear by default unless the panel opts out.

```rust,standalone_crate {preview="A Deliver after picker with hour, minute, second and AM or PM segments holding 06:30:00 PM."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((TimePicker::new(Order::deliver_after).seconds(),))
}
# fn main() {}
```

[`seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.seconds)

## Bounds

The server checks these limits when saving. Browser controls guide selection within the same limits.

### Earliest time [#min_time]

Reject a `civil::Time` earlier than the bound. Repeated calls retain the latest minimum.

[`min_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.min_time)

### Latest time [#max_time]

Reject a `civil::Time` later than the bound. Repeated calls retain the earliest maximum.

[`max_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.max_time)

### Minute increments [#minutes_step]

Require a minute divisible by a step from 1 to 59. Invalid steps stop boot. The time control lists permitted whole-minute values.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{Form, TimePicker};
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
TimePicker::new(Order::deliver_after).minutes_step(15)
#     ,))
# }
# fn main() {}
```

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.minutes_step)

### Browser-native input [#native]

Use the browser’s own date or time input. It receives bounds but does not draw the designed calendar options or stepped list; the server still checks rules.

```rust,standalone_crate {preview="A native Deliver after time input holding 18:30."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((TimePicker::new(Order::deliver_after)
        .without_seconds()
        .native(),))
}
# fn main() {}
```

[`native` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.native)

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil;

#[laravel::test]
async fn couriers_dont_deliver_at_night(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let late = FormData::new().set(Order::deliver_after, civil::time(22, 0, 0, 0));

    app.halogen()
        .update::<OrderResource>(&order.number, late)
        .acting_as(&staff)
        .submitted_from(&app.halogen().edit_url::<OrderResource>(&order.number))
        .await
        .assert_redirect_back_with_errors(&["deliver_after"]);
    Ok(())
}
```

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)

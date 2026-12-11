---
title: TimePicker
description: Choose a time of day without a date or time zone, with server-enforced bounds and minute steps.
type: reference
related:
  - forms/date-time-picker
  - forms/date-range-picker
  - forms/field-basics
  - testing/forms
prerequisites:
  - forms
filament: TimePicker
---

`TimePicker` collects a time of day independently of any date or time zone.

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

The designed control uses locale-aware hour, minute and second segments. Users can type segments or change them with arrow keys. A minute step displays a list of permitted times instead, such as half-hour choices between 08:00 and 20:00.

**Binds to:** `civil::Time` and `Option<civil::Time>`, sent as `HH:MM:SS` or `HH:MM` without seconds. Clearing a nullable value writes `null`. Use [`DateTimePicker`](date-time-picker.md) when the value includes a day.

**Compiles only on:** columns storing a time of day.

<details>
<summary>A time picker bound to a timestamp column</summary>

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

| Method | Takes | Does |
|---|---|---|
| [`default`](#default), [`default_using`](#default_using) | `civil::Time`, or `Fn(&User) -> civil::Time` | The time a create form starts with |
| [`without_seconds`](#without_seconds), [`seconds`](#seconds) | | Leaves out or shows the seconds |
| [`min_time`](#min_time), [`max_time`](#max_time) | `civil::Time` | Bounds the time |
| [`minutes_step`](#minutes_step) | `u8` | Allows only the minutes on the step |
| [`native`](#native) | | Uses the browser's own input |

Labels, helper text and access restrictions use the shared [field options](field-basics.md).

## Values



### `default`

`TimePicker::default` supplies the Create time, including when the create request omits the field.

```rust,standalone_crate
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

### `default_using`

`TimePicker::default_using` calculates the Create time from the panel user opening the page. Return a `civil::Time` from the closure.

[`default_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.default_using)

### `without_seconds`

`without_seconds` shows hours and minutes. The panel’s [form defaults](field-basics.md) can also omit seconds. Saving an untouched value preserves its stored seconds.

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

### `seconds`

`seconds` shows a seconds segment even when panel defaults omit it:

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



### `min_time`

`TimePicker::min_time` enforces the earliest time in both the control and server validation. Multiple lower bounds retain the latest. An earlier value produces "The deliver after field must be a time after or equal to 08:00:00."

[`min_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.min_time)

### `max_time`

`TimePicker::max_time` enforces the latest time. Multiple upper bounds retain the earliest.

[`max_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.max_time)

### `minutes_step`

`TimePicker::minutes_step` accepts steps from 1 to 59 and requires whole-minute times whose minute is a multiple of the step. The list contains permitted times within the bounds. An off-step value produces "The deliver after field's minutes must be a multiple of 30." An invalid step prevents boot.

```rust,standalone_crate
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

### `native`

`native` uses the browser’s time input with the configured bounds. It omits the designed stepped-time list; the server still validates a minute step. Appearance follows the browser and locale.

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

Send an out-of-bounds time through `FormData` and assert its field error. The [form testing guide](../testing/forms.md) explains the helpers.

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

- Reference: [`DateTimePicker` and `DatePicker`](date-time-picker.md), for a time on a day
- Reference: [`DateRangePicker`](date-range-picker.md)
- Reference: [Field basics](field-basics.md)
- Testing: [Test forms](../testing/forms.md)
- [`TimePicker` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html)

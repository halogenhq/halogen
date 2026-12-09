---
title: TimePicker
description: A field that picks a time of day, with no date or time zone, with bounds and a minutes step that the server enforces.
type: reference
related:
  - forms/date-time-picker
  - forms/date-range-picker
  - forms/field-basics
  - testing/forms
prerequisites:
  - forms
filament: TimePicker
preview: An order's form ending in a Deliver after time picker set to 18:30.
---

`TimePicker` is a field that picks a time of day, for a column that holds no date and no time zone.

![An order's "Deliver after" picker with its list open on the half hours from 08:00 to 20:00, and 17:30 chosen](/previews/forms/time-picker.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

The picker shows the hours, the minutes and the seconds as segments that the keyboard types and the arrow keys step, on the clock of the user's locale. With a minutes step, it lists the times the step allows instead. It sends the time as `HH:MM:SS`, or `HH:MM` without seconds, which no time zone shifts, and an empty input writes `null` to an `Option` column.

**Binds to:** `civil::Time` or `Option<civil::Time>`. A time on a day, or an instant, is a [`DateTimePicker`](date-time-picker.md)'s.

**Compiles only on a time column:**

<details>
<summary><code>TimePicker::new</code> on a <code>Timestamp</code> column</summary>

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
| [`default`](#default), [`default_with`](#default_with) | `civil::Time`, or `Fn(&User) -> civil::Time` | The time a create form starts with |
| [`without_seconds`](#without_seconds), [`seconds`](#seconds) | | Leaves out or shows the seconds |
| [`min_time`](#min_time), [`max_time`](#max_time) | `civil::Time` | Bounds the time |
| [`minutes_step`](#minutes_step) | `u8` | Allows only the minutes on the step |
| [`native`](#native) | | Uses the browser's own input |

`TimePicker` also takes every [field option](field-basics.md), such as `label`, `required`, `helper_text` and `hidden_on`.

## Values

### `default`

The time a create page starts with, which a create also writes when its input leaves the field out.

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

### `default_with`

Works the starting time out when the create page opens, from the user who opens it. The closure takes the panel's user type and returns a `civil::Time`.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.default_with)

### `without_seconds`

Picks hours and minutes only, and writes times without seconds. A picker shows seconds unless the panel's [form defaults](field-basics.md) leave them out, as Shop's do.

[`without_seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.without_seconds)

### `seconds`

Shows the seconds on a panel whose form defaults leave them out.

[`seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.seconds)

## Bounds

### `min_time`

Rejects times before this one, which the picker doesn't offer either. Each call adds a bound, so the latest one holds. A time before it fails with "The deliver after field must be a time after or equal to 08:00:00."

[`min_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.min_time)

### `max_time`

Rejects times after this one, as `min_time` rejects those before it. Each call adds a bound, so the earliest one holds.

[`max_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.max_time)

### `minutes_step`

Allows only the times whose minute is a multiple of the step, from 1 to 59. The picker then lists the times the step allows between `min_time` and `max_time`, in whole minutes. The server refuses any other time with "The deliver after field's minutes must be a multiple of 30." A step outside 1 to 59 stops the panel's boot.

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

Puts the browser's own time input in place of the segments, drawn and worded by the browser. It keeps the bounds but not the list of stepped times, which the server still checks.

[`native` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.native)

## Testing

Send a time with `FormData` and assert the field's error when it falls outside the bounds. [Test forms](../testing/forms.md) covers the helpers.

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

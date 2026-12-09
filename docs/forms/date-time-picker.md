---
title: DateTimePicker and DatePicker
description: Fields that pick an instant, a wall time or a day in the panel's time zone, with bounds, disabled dates and steps the server enforces.
type: reference
related:
  - forms/date-range-picker
  - forms/time-picker
  - panels/time-zones
  - forms/validation
  - testing/forms
prerequisites:
  - forms
filament: DateTimePicker
preview: An order's form with its number, customer, total and shipping country, and the Placed at and Shipped at pickers filled in.
---

`DateTimePicker` is a field that picks a date and a time of day. `DatePicker` is the same field without the time.

![An order's "Placed at" picker with its calendar open on March, the 14th chosen, a time input showing 09:30 and "EST" beside it](/previews/forms/date-time-picker.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Date, DateTimePicker, Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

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
            DateTimePicker::new(Order::placed_at).required().before_date(Date::Now),
            DateTimePicker::new(Order::shipped_at).after_or_equal(Order::placed_at),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::placed_at).date_time().sortable(),))
    }
}
# fn main() {}
```

`Order::placed_at` is a `Timestamp`, an instant. The picker reads and shows it in the [panel's time zone](../panels/time-zones.md), names that zone's offset beside the input with the zone's name in its tooltip, and the column stores it in UTC. The server refuses a placed time in the future, and a shipped time before it, each with the field's error.

The picker is a date input with a calendar button at its end, beside a time input. The date input reads a date typed in the user's language, such as `3/14/2027` in American English, or an ISO date, once the user presses Enter or leaves it. The time input takes its parts one at a time on the clock of the user's locale, and the arrow keys step the part that has the focus. A date picked without a time takes midnight until the user sets one. In a narrow container, such as an aside, the time wraps under the date.

**Binds to:** `Timestamp`, `civil::Date` or `civil::DateTime`, or an `Option` of one. An empty input writes `null` to an `Option` column.

| Column | The picker picks | It sends |
|---|---|---|
| `Timestamp` | An instant, shown in a time zone | RFC 3339, in UTC |
| `civil::DateTime` | A wall time: a date and a time of day that no zone shifts | `YYYY-MM-DDTHH:MM:SS` |
| `civil::Date` | A day | `YYYY-MM-DD` |

**Compiles only on a date column:**

<details>
<summary><code>DateTimePicker::new</code> on a text column</summary>

```text
error[E0277]: a date component can't show a column of type `String`
   --> src/admin/resources/orders.rs:6:9
    |
  6 |         DateTimePicker::new(Order::number),
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column isn't a `Timestamp`, a `Date` or a `DateTime`
    |
    = help: the trait `DateTime` is not implemented for `String`
    = note: date components take a `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one
```

</details>

## DatePicker

`DatePicker::new(column)` is `DateTimePicker::new(column).without_time()`: it picks a day, and takes every option on this page. On a `civil::Date` column, a `DateTimePicker` picks a day anyway.

```rust,standalone_crate
# use app::*;
# use halogen::form::{DatePicker, Form};
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
DatePicker::new(Customer::birthday).helper_text("The shop sends a coupon on the day.")
#     ,))
# }
# fn main() {}
```

A day picked for a `Timestamp` column is stored as midnight UTC on that day, so it reads as the same day in every zone. A day picked for a `civil::DateTime` column is stored as that day's midnight.

[`DatePicker` on docs.rs](https://docs.rs/halogen/latest/halogen/form/enum.DatePicker.html)

## Options

| Method | Takes | Does |
|---|---|---|
| [`default`](#default), [`default_with`](#default_with) | a date, or `Fn(&User) -> date` | The value a create form starts with |
| [`without_time`](#without_time) | | Picks a day only |
| [`without_seconds`](#without_seconds), [`seconds`](#seconds) | | Leaves out or shows the seconds |
| [`timezone`](#timezone) | `&str` | Shows an instant in another zone |
| [`min_date`](#min_date), [`max_date`](#max_date) | `civil::Date` | Bounds the days offered and saved |
| [`after_date`](#after_date), [`before_date`](#before_date) | `Date` | Requires a moment after or before now, or today |
| [`after`](#after), [`after_or_equal`](#after_or_equal), [`before`](#before), [`before_or_equal`](#before_or_equal) | a date column | Compares with another date field |
| [`disabled_dates`](#disabled_dates) | `civil::Date`s | Strikes days out of the calendar |
| [`hours_step`](#hours_step), [`minutes_step`](#minutes_step), [`seconds_step`](#seconds_step) | `u8` | Allows only times on the step |
| [`first_day_of_week`](#first_day_of_week) | `Weekday` | The day the calendar's weeks start on |
| [`default_focused_date`](#default_focused_date) | `civil::Date` | The month an empty calendar opens on |
| [`close_on_date_selection`](#close_on_date_selection) | `bool` | Keeps the calendar open after a pick |
| [`native`](#native) | | Uses the browser's own input |
| [`prefix_icon`](#prefix_icon), [`suffix_icon`](#suffix_icon) | `Icon` | An icon before or after the input |

Both pickers also take every [field option](field-basics.md), such as `label`, `required`, `helper_text` and `hidden_on`.

## Values

### `default`

The value a create page starts with, which a create also writes when its input leaves the field out. It takes a value of the column, or a `civil::Date` after `without_time`. A default the column can't hold stops the panel's boot.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, DateTimePicker};
# use laravel::time::civil;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
DateTimePicker::new(Product::sale_starts_at)
    .without_time()
    .default(civil::date(2027, 11, 26))
#     ,))
# }
# fn main() {}
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default)

### `default_with`

Works the value out when the create page opens, from the user who opens it and from the time.

```rust,standalone_crate
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use laravel::time::Timestamp;
# use crate::models::{Order, User};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// A phone order is placed as the call ends.
DateTimePicker::new(Order::placed_at).default_with(|_: &User| Timestamp::now())
#     ,))
# }
# fn main() {}
```

A value the column can't hold is a server error when the page opens.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default_with)

## Time

### `without_time`

Picks a day only, as [`DatePicker`](#datepicker) does.

[`without_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_time)

### `without_seconds`

Picks hours and minutes only, and writes times without seconds. A picker shows seconds unless the panel's [form defaults](field-basics.md) leave them out; Shop's panel does, with `FormDefaults::new().without_seconds()`, because its orders are placed and shipped to the minute.

[`without_seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_seconds)

### `seconds`

Shows the seconds on one picker of a panel whose form defaults leave them out.

[`seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.seconds)

### `timezone`

Shows an instant in this IANA zone, rather than the panel's, and names it beside the input. The browser still sends the instant in UTC, so only what the user reads and types changes. The bounds and steps read the instant in this zone too.

```rust,standalone_crate
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The warehouse hands parcels to the carrier on Chicago time.
DateTimePicker::new(Order::shipped_at).timezone("America/Chicago")
#     ,))
# }
# fn main() {}
```

The panel fails to boot when the zone isn't in the IANA database ("`America/Chicgo` isn't a time zone: …"), when a picker gets a second zone, or when the column is a `civil::Date` or `civil::DateTime`: "the `birthday` picker shows a date or a wall time, which no time zone shifts, so it takes no `timezone`".

[`timezone` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.timezone)

## Bounds

The server checks every bound when the form saves, whatever the browser sent.

### `min_date`

Rejects days before this one, which the calendar doesn't offer either. An instant's day is its day in the picker's zone, a wall time's day is its own, and a picker without a time compares the day picked. Each call adds a bound, so the latest one holds.

```rust,standalone_crate
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use laravel::time::civil;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The shop opened on 1 March 2024; older orders came from its market stall.
DateTimePicker::new(Order::placed_at).min_date(civil::date(2024, 3, 1))
#     ,))
# }
# fn main() {}
```

A day outside the bounds fails with "The placed at field must be a date after or equal to 2024-03-01."

[`min_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.min_date)

### `max_date`

Rejects days after this one, as `min_date` rejects those before it. Each call adds a bound, so the earliest one holds.

[`max_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.max_date)

### `after_date`

Requires a value after the moment the server validates: `Date::Now` a later moment, `Date::Today` a later day in the picker's zone. The server reads the time from Laravel for Rust's clock, so a test that travels in time moves it along.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Date, DateTimePicker, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
DateTimePicker::new(Product::sale_starts_at).after_date(Date::Now)
#     ,))
# }
# fn main() {}
```

[`after_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after_date)

### `before_date`

Requires a value before now with `Date::Now`, or before today with `Date::Today`, as `after_date` requires one after.

[`before_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before_date)

### `after`

Requires a date after another date field's value. The other field must be on the form, so that the input holds its value.

[`after` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after)

### `after_or_equal`

Requires a date on or after another date field's value.

```rust,standalone_crate
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
DateTimePicker::new(Product::sale_starts_at),
DateTimePicker::new(Product::sale_ends_at).after_or_equal(Product::sale_starts_at)
#     ,))
# }
# fn main() {}
```

For a start and an end that the user picks together, a [`DateRangePicker`](date-range-picker.md) does this on one calendar.

[`after_or_equal` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after_or_equal)

### `before`

Requires a date before another date field's value.

[`before` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before)

### `before_or_equal`

Requires a date on or before another date field's value.

[`before_or_equal` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before_or_equal)

### `disabled_dates`

Strikes these days out of the calendar, and the server refuses them with "The shipped at field must be a date that can be picked, which 2026-12-25 isn't." An instant's day is read in the picker's zone. Each call adds days.

```rust,standalone_crate
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use laravel::time::civil;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The carrier doesn't collect on public holidays.
DateTimePicker::new(Order::shipped_at)
    .disabled_dates([civil::date(2026, 12, 25), civil::date(2027, 1, 1)])
#     ,))
# }
# fn main() {}
```

[`disabled_dates` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.disabled_dates)

## Steps

### `hours_step`

Allows only the times whose hour is a multiple of the step, counted in the picker's zone, from 1 to 23. The time input becomes a list of the times the steps allow, in whole minutes, and still shows a stored time that falls between them until the user changes it.

[`hours_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.hours_step)

### `minutes_step`

Allows only the times whose minute is a multiple of the step, from 1 to 59.

```rust,standalone_crate
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
// Sales start on the quarter hour, when the store's cache refreshes.
DateTimePicker::new(Product::sale_starts_at).minutes_step(15)
#     ,))
# }
# fn main() {}
```

A time off the step fails with "The sale starts at field's minutes must be a multiple of 15." An hours or minutes step asks for whole minutes, so a time with seconds fails with "The sale starts at field must be a time in whole minutes."

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.minutes_step)

### `seconds_step`

Allows only the times whose second is a multiple of the step, from 1 to 59, and shows the seconds. A step outside its range, for any unit, stops the panel's boot.

[`seconds_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.seconds_step)

## Calendar

### `first_day_of_week`

Starts the calendar's weeks on this day, such as `Weekday::Monday`, rather than on the day the user's locale starts them.

```rust,standalone_crate
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use laravel::time::Weekday;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
DateTimePicker::new(Order::shipped_at).first_day_of_week(Weekday::Monday)
#     ,))
# }
# fn main() {}
```

[`first_day_of_week` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.first_day_of_week)

### `default_focused_date`

Opens an empty picker's calendar on this date rather than today, such as the first day of a sale most of the products join.

[`default_focused_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default_focused_date)

### `close_on_date_selection`

Whether picking a date closes the calendar. It does unless set to `false`, since the time has an input of its own.

[`close_on_date_selection` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.close_on_date_selection)

### `native`

Puts the browser's own date and time input in place of the calendar and the time input, drawn and worded by the browser. It keeps the bounds, but neither the calendar's options nor the list of stepped times; the server still checks them all.

[`native` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.native)

### `prefix_icon`

Shows an icon before the input.

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.prefix_icon)

### `suffix_icon`

Shows an icon after the input, before the calendar button.

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.suffix_icon)

## Testing

Send a value with `FormData` and assert the field's error. [Test forms](../testing/forms.md) covers the helpers, and [Time zones and formatting](../panels/time-zones.md) the zone a test request reads.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Customer, Order, User};
use halogen::testing::prelude::*;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};

#[laravel::test]
async fn an_order_cant_be_placed_tomorrow(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let input = FormData::new()
        .set(Order::number, "10500")
        .set(Order::customer_id, customer.id)
        .set(Order::total, Decimal::from(120))
        .set(Order::shipping_country, "Canada")
        .set(Order::placed_at, Timestamp::now() + 24.hours());

    app.halogen()
        .store::<OrderResource>(input)
        .acting_as(&staff)
        .submitted_from(&app.halogen().create_url::<OrderResource>())
        .await
        .assert_redirect_back_with_errors(&["placed_at"]);
    Ok(())
}
```

## See also

- Reference: [`DateRangePicker`](date-range-picker.md), for a start and an end on one calendar
- Reference: [`TimePicker`](time-picker.md), for a time of day alone
- How-to: [Time zones and formatting](../panels/time-zones.md)
- Testing: [Test forms](../testing/forms.md)
- [`DateTimePicker` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html)

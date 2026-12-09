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

`DateTimePicker` selects a date and time; `DatePicker` selects a day.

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

The order form rejects a future placement time or a shipment before placement. A `Timestamp` represents an instant: the picker displays it in the [panel's time zone](../panels/time-zones.md) and sends UTC. The offset appears beside the control, with the zone name in its tooltip.

Users can type a date in their locale or in ISO format, then press Enter or leave the input. A calendar button provides another way to select it. The adjacent time control accepts keyboard entry and arrow-key stepping for each part. Choosing a date without a time uses midnight. The time control wraps below the date in narrow containers.

**Binds to:** `Timestamp`, `civil::Date`, `civil::DateTime` and their `Option` equivalents. Clearing a nullable field writes `null`.

| Column | The picker picks | It sends |
|---|---|---|
| `Timestamp` | An instant, shown in a time zone | RFC 3339, in UTC |
| `civil::DateTime` | A wall time: a date and a time of day that no zone shifts | `YYYY-MM-DDTHH:MM:SS` |
| `civil::Date` | A day | `YYYY-MM-DD` |

**Compiles only on:** date columns.

<details>
<summary>A date-time picker bound to a text column</summary>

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

## Options

| Method | Takes | Does |
|---|---|---|
| [`default`](#default), [`default_with`](#default_with) | a date, or `Fn(&User) -> date` | The value a create form starts with |
| [`without_time`](#without_time) | | Picks a day only |
| [`without_seconds`](#without_seconds), [`seconds`](#seconds) | | Leaves out or shows the seconds |
| [`timezone`](#timezone) | `&str` | Shows an instant in another zone |
| [`min_date`](#min_date), [`max_date`](#max_date) | `civil::Date` | Bounds the days offered and saved |
| [`after_date`](#after_date), [`before_date`](#before_date) | `Date` | Requires a moment after or before the current moment or day |
| [`after`](#after), [`after_or_equal`](#after_or_equal), [`before`](#before), [`before_or_equal`](#before_or_equal) | a date column | Compares with another date field |
| [`disabled_dates`](#disabled_dates) | `civil::Date`s | Strikes days out of the calendar |
| [`hours_step`](#hours_step), [`minutes_step`](#minutes_step), [`seconds_step`](#seconds_step) | `u8` | Allows only times on the step |
| [`first_day_of_week`](#first_day_of_week) | `Weekday` | The day the calendar's weeks start on |
| [`default_focused_date`](#default_focused_date) | `civil::Date` | The month an empty calendar opens on |
| [`close_on_date_selection`](#close_on_date_selection) | `bool` | Keeps the calendar open after a pick |
| [`native`](#native) | | Uses the browser's own input |
| [`prefix_icon`](#prefix_icon), [`suffix_icon`](#suffix_icon) | `Icon` | An icon before or after the input |

Both constructors also take every [field option](field-basics.md).

## DatePicker

`DatePicker::new(column)` constructs `DateTimePicker::new(column).without_time()` and supports the same options. A `civil::Date` column always selects a day.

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

For a `Timestamp`, selecting a day stores midnight UTC and displays the calendar day without zone conversion. For `civil::DateTime`, it stores midnight without an offset.

[`DatePicker` on docs.rs](https://docs.rs/halogen/latest/halogen/form/enum.DatePicker.html)

## Values

### `default`

Sets the create value and supplies it when the request omits the field. Pass a value matching the column, or a `civil::Date` after `without_time`. An incompatible value stops boot.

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

Computes the create value when the page opens, using the panel user or the time. An incompatible result causes a server error.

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

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default_with)

## Time

### `without_time`

Removes the time control and selects calendar days, as [`DatePicker`](#datepicker) does.

[`without_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_time)

### `without_seconds`

Omits seconds from entered times. Seconds display by default unless the panel's [form defaults](field-basics.md) disable them. Shop uses `FormDefaults::new().without_seconds()`.

[`without_seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_seconds)

### `seconds`

Enables seconds for this picker when the panel default omits them.

[`seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.seconds)

### `timezone`

Displays and interprets instants in the supplied IANA zone. Bounds and steps use that zone too; submitted instants remain UTC.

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

Invalid names stop boot, for example "`America/Chicgo` isn't a time zone: …". Declaring a second zone also stops boot. Date and wall-time columns reject the option with "the `birthday` picker shows a date or a wall time, which no time zone shifts, so it takes no `timezone`".

[`timezone` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.timezone)

## Bounds

The calendar restricts selectable values, and the server checks the rules on save.

### `min_date`

Sets the earliest permitted day. An instant uses its date in the picker's zone; a wall time uses its own date. A date-only picker compares the selected day. Repeated calls keep every constraint, making the latest minimum effective.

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

Earlier dates fail with "The placed at field must be a date after or equal to 2024-03-01."

[`min_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.min_date)

### `max_date`

Sets the latest permitted day. Repeated calls make the earliest maximum effective.

[`max_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.max_date)

### `after_date`

Compares against the server clock during validation. `Date::Now` requires a later moment; `Date::Today` requires a later calendar day in the picker's zone. Laravel for Rust's test clock controls this comparison.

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

Requires a moment before `Date::Now` or a day before `Date::Today`.

[`before_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before_date)

### `after`

Requires a value strictly after another date field. Include that field on the form so its submitted value is available.

[`after` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after)

### `after_or_equal`

Allows the same value as another date field or a later one.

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

Use [`DateRangePicker`](date-range-picker.md) to select both ends on one calendar.

[`after_or_equal` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after_or_equal)

### `before`

Requires a value strictly before another date field.

[`before` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before)

### `before_or_equal`

Allows the same value as another date field or an earlier one.

[`before_or_equal` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before_or_equal)

### `disabled_dates`

Disables listed days in the calendar and rejects them on the server. Calls accumulate dates. An instant's day uses the picker's zone.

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

Selecting a disabled day fails with "The shipped at field must be a date that can be picked, which 2026-12-25 isn't."

[`disabled_dates` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.disabled_dates)

## Steps

### `hours_step`

Requires the hour to be a multiple of a step from 1 to 23. The time control lists permitted times and retains an existing off-step value until edited. Instants use the picker's zone.

[`hours_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.hours_step)

### `minutes_step`

Requires the minute to be a multiple of a step from 1 to 59.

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

An off-step value produces "The sale starts at field's minutes must be a multiple of 15." Hour or minute steps also require whole minutes unless `seconds_step` is set. Otherwise nonzero seconds produce "The sale starts at field must be a time in whole minutes."

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.minutes_step)

### `seconds_step`

Requires the second to be a multiple of a step from 1 to 59 and displays seconds. An out-of-range step for any unit stops boot.

[`seconds_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.seconds_step)

## Calendar

### `first_day_of_week`

Overrides the locale's first weekday, for example with `Weekday::Monday`.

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

Chooses the date an empty calendar opens on. Without it, the calendar opens on today.

[`default_focused_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default_focused_date)

### `close_on_date_selection`

Controls whether selecting a day closes the calendar. The default is `true`; pass `false` to leave it open.

[`close_on_date_selection` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.close_on_date_selection)

### `native`

Uses the browser's date or date-time input. Browser controls receive bounds but do not display the designed calendar options or stepped-time list. Server rules still apply.

[`native` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.native)

### `prefix_icon`

Places an icon before the input.

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.prefix_icon)

### `suffix_icon`

Places an icon after the input text, before the calendar button.

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.suffix_icon)

## Testing

Submit a date with `FormData` and assert the field error. [Test forms](../testing/forms.md) describes the helpers, and [Time zones and formatting](../panels/time-zones.md) explains the request zone.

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

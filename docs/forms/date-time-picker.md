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
---

`DateTimePicker` picks a date and time; `DatePicker` picks a calendar day.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order's form with its number, customer, total and shipping country, and the Placed at and Shipped at pickers filled in."}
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

The order form requires placement before the server clock and shipment at or after placement. A `Timestamp` identifies an instant. The picker shows it in the [panel's time zone](../panels/time-zones.md), displays the offset beside the input and sends UTC. The zone name appears in a tooltip.

Users can enter a locale-formatted or ISO date and apply it with Enter or by leaving the input. The calendar button opens a date selector. The adjacent time input supports typing and arrow-key stepping for each part; it wraps below the date in narrow containers. Selecting a date without a time uses midnight.

**Binds to:** `Timestamp`, `civil::Date`, `civil::DateTime` and nullable versions of each. Clearing a nullable input writes `null`.

| Column | The picker picks | It sends |
|---|---|---|
| `Timestamp` | An instant, shown in a time zone | RFC 3339, in UTC |
| `civil::DateTime` | A wall time: a date and a time of day that no zone shifts | `YYYY-MM-DDTHH:MM:SS` |
| `civil::Date` | A day | `YYYY-MM-DD` |

**Compiles only on:** date columns.

<details>
<summary>Compiler rejection</summary>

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
| [`default`](#default), [`default_using`](#default_using) | a date, or `Fn(&User) -> date` | The value a create form starts with |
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
| [`without_closing_on_date_selection`](#without_closing_on_date_selection) | | Keeps the calendar open after a pick |
| [`native`](#native) | | Uses the browser's own input |
| [`prefix_icon`](#prefix_icon), [`suffix_icon`](#suffix_icon) | `Icon` | An icon before or after the input |

Both constructors accept the shared [field options](field-basics.md).

## DatePicker

`DatePicker::new(column)` returns `DateTimePicker::new(column).without_time()`, so it accepts the same options. A `civil::Date` column always uses date-only selection:

```rust,standalone_crate {preview="A Birthday date picker holding April 12, 1988, with the helper text The shop sends a coupon on the day under it."}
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

For a `Timestamp`, a selected day stores midnight UTC and displays without zone conversion. For `civil::DateTime`, it stores midnight with no offset.

[`DatePicker` on docs.rs](https://docs.rs/halogen/latest/halogen/form/enum.DatePicker.html)

## Values

### `default`

`DateTimePicker::default` supplies the Create value, including when a create request omits the field. Use the column's value type, or a `civil::Date` after `without_time`. A value incompatible with the column stops boot:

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

### `default_using`

`DateTimePicker::default_using` computes the Create value when the page opens. The closure receives the panel user and can read the clock. An incompatible result causes a server error:

```rust,standalone_crate
# use app::*;
# use halogen::form::{DateTimePicker, Form};
# use laravel::time::Timestamp;
# use crate::models::{Order, User};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// A phone order is placed as the call ends.
DateTimePicker::new(Order::placed_at).default_using(|_: &User| Timestamp::now())
#     ,))
# }
# fn main() {}
```

[`default_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default_using)

## Time

### `without_time`

`DateTimePicker::without_time` selects calendar days without a time control, matching [`DatePicker`](#datepicker).

[`without_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_time)

### `without_seconds`

`DateTimePicker::without_seconds` leaves hours and minutes in the time control. Seconds display by default unless the panel's [form defaults](field-basics.md) omit them. Shop sets `FormDefaults::new().without_seconds()`.

[`without_seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_seconds)

### `seconds`

`DateTimePicker::seconds` shows seconds for this field even when the panel default omits them.

[`seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.seconds)

### `timezone`

`DateTimePicker::timezone` sets the IANA zone used to display and interpret an instant. Bounds and time steps use that zone; the submitted instant remains UTC:

```rust,standalone_crate {preview="A Shipped at picker showing November 15, 2026 at 10:05 in Chicago time, with the GMT-6 offset beside it."}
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

[`timezone` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.timezone)

Invalid names stop boot with an error such as "`America/Chicgo` isn't a time zone: …". A second zone declaration also stops boot. Date and wall-time columns reject the option with "the `birthday` picker shows a date or a wall time, which no time zone shifts, so it takes no `timezone`".

## Bounds

The calendar restricts selections, and the server enforces date rules when the form saves.

### `min_date`

`DateTimePicker::min_date` sets the earliest permitted day. Instants use their date in the picker's zone; wall times use their own date. Date-only pickers compare the selected day. Repeated calls accumulate bounds, so the latest minimum applies:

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

[`min_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.min_date)

An earlier value fails with "The placed at field must be a date after or equal to 2024-03-01."

### `max_date`

`DateTimePicker::max_date` sets the latest permitted day. If called more than once, the earliest maximum applies.

[`max_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.max_date)

### `after_date`

`DateTimePicker::after_date` compares against the server clock at validation time. `Date::Now` requires a later moment; `Date::Today` requires a later day in the picker's zone. Laravel for Rust's test clock controls the comparison:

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

`DateTimePicker::before_date` requires a moment earlier than `Date::Now` or a day earlier than `Date::Today`.

[`before_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before_date)

### `after`

`DateTimePicker::after` requires a value strictly later than another date field. Include that field in the form so its submitted value is available.

[`after` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after)

### `after_or_equal`

`DateTimePicker::after_or_equal` accepts the same value as another date field or a later value:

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

[`after_or_equal` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after_or_equal)

Choose [`DateRangePicker`](date-range-picker.md) when both ends should share a calendar.

### `before`

`DateTimePicker::before` requires a value strictly earlier than another date field.

[`before` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before)

### `before_or_equal`

`DateTimePicker::before_or_equal` accepts the same value as another date field or an earlier value.

[`before_or_equal` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before_or_equal)

### `disabled_dates`

`DateTimePicker::disabled_dates` strikes specified days out of the calendar and rejects them on save. Calls accumulate days. For instants, the rule reads the day in the picker's zone:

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

A rejected day produces "The shipped at field must be a date that can be picked, which 2026-12-25 isn't."

## Steps

### `hours_step`

`DateTimePicker::hours_step` requires an hour divisible by a step from 1 to 23. The control lists permitted times but retains an existing off-step value until edited. Instants use the picker's zone.

[`hours_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.hours_step)

### `minutes_step`

`DateTimePicker::minutes_step` requires a minute divisible by a step from 1 to 59. This product field offers quarter-hour times:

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

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.minutes_step)

An off-step minute produces "The sale starts at field's minutes must be a multiple of 15." Hour and minute steps require whole minutes unless `seconds_step` is set. Otherwise nonzero seconds produce "The sale starts at field must be a time in whole minutes."

### `seconds_step`

`DateTimePicker::seconds_step` shows seconds and requires them to be divisible by a step from 1 to 59. A step outside the permitted range for any unit stops boot.

[`seconds_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.seconds_step)

## Calendar

### `first_day_of_week`

`DateTimePicker::first_day_of_week` replaces the locale's starting weekday, for example with Monday:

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

`DateTimePicker::default_focused_date` selects the date an empty calendar opens on. Without it, the calendar opens on today.

[`default_focused_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default_focused_date)

### `without_closing_on_date_selection`

Picking a day closes the calendar, since the time has an input of its own beside the date's. `DateTimePicker::without_closing_on_date_selection` keeps the calendar open after a pick, for a form where people often correct the day they chose.

[`without_closing_on_date_selection` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_closing_on_date_selection)

### `native`

`DateTimePicker::native` uses the browser's own date or date-time input. It receives bounds but does not show the designed calendar options or stepped-time list. Server validation still enforces the rules.

[`native` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.native)

### `prefix_icon`

`DateTimePicker::prefix_icon` draws an icon before the date input.

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.prefix_icon)

### `suffix_icon`

`DateTimePicker::suffix_icon` draws an icon after the input text and before the calendar button.

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.suffix_icon)

## Testing

Send a date through `FormData` and assert the field error. [Test forms](../testing/forms.md) explains the request helpers; [Time zones and formatting](../panels/time-zones.md) explains the request zone.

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

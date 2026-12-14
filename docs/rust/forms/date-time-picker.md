---
title: DateTimePicker and DatePicker
description: DateTimePicker edits dates and times; DatePicker selects calendar days.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: DateTimePicker
---

Use `DateTimePicker` for an instant or a local date and time. Use `DatePicker` when only the calendar day matters.

## Usage

`OrderResource::form` requires the order time to precede the server clock. Shipment may occur at the same time or later. The table sorts by the time the order was placed.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form with its number, customer, total and shipping country, and the Placed at and Shipped at pickers filled in."'}

**Binds to:** `Timestamp`, `civil::DateTime`, `civil::Date` and their nullable forms.

**Compiles only on:** columns implementing `DateTime + FormValue`. Clearing a nullable value writes `null`.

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | `default` | A value compatible with the column | Set a starting date. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the starting value. |
| [Calendar days](#without_time) | `without_time` | None | Pick a day alone. |
| [Hours and minutes](#without_seconds) | `without_seconds` | None | Use whole minutes. |
| [Visible seconds](#seconds) | `seconds` | None | Include seconds. |
| [Display time zone](#timezone) | `timezone` | `&str` | Choose a display zone. |
| [Earliest day](#min_date) | `min_date` | `civil::Date` | Limit the first day. |
| [Latest day](#max_date) | `max_date` | `civil::Date` | Limit the last day. |
| [After the server clock](#after_date) | `after_date` | `Date` | Require a future value. |
| [Before the server clock](#before_date) | `before_date` | `Date` | Require a past value. |
| [Later than another field](#after) | `after` | a date column | Require a later value. |
| [No earlier than another field](#after_or_equal) | `after_or_equal` | a date column | Allow equality or later. |
| [Earlier than another field](#before) | `before` | a date column | Require an earlier value. |
| [No later than another field](#before_or_equal) | `before_or_equal` | a date column | Allow equality or earlier. |
| [Unavailable days](#disabled_dates) | `disabled_dates` | `civil::Date`s | Exclude individual days. |
| [Hour increments](#hours_step) | `hours_step` | `u8` | Restrict the hour. |
| [Minute increments](#minutes_step) | `minutes_step` | `u8` | Restrict the minute. |
| [Second increments](#seconds_step) | `seconds_step` | `u8` | Restrict the second. |
| [Starting weekday](#first_day_of_week) | `first_day_of_week` | `Weekday` | Start weeks on a chosen day. |
| [Empty calendar position](#default_focused_date) | `default_focused_date` | `civil::Date` | Position an empty calendar. |
| [Calendar after selection](#without_closing_on_date_selection) | `without_closing_on_date_selection` | None | Keep the calendar open. |
| [Browser-native input](#native) | `native` | None | Use the browser picker. |
| [Leading icon](#prefix_icon) | `prefix_icon` | `Icon` | Add an icon before the value. |
| [Trailing icon](#suffix_icon) | `suffix_icon` | `Icon` | Add an icon after the value. |

See [Field basics](field-basics.md) for shared settings and [Validation rules](validation-rules.md#date-comparisons) for messages.

## Date-only selection [#datepicker]

`DatePicker::new` builds a `DateTimePicker` with `without_time`. Use it for `Customer::birthday` in the customer form. The coupon depends on a day, so the user never enters a time.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/3]{meta='preview="A Birthday date picker holding April 12, 1988, with the helper text The shop sends a coupon on the day under it."'}

[`DatePicker` on docs.rs](https://docs.rs/halogen/latest/halogen/form/enum.DatePicker.html)

## Values

Create uses the field default when a writable input is missing. Edit reads the record.

### Initial value [#default]

In a product form, start the sale on 26 November 2027. With time entry off, supply a `civil::Date`.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/4]{meta='title="src/admin/resources/products.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default)

### Initial value from the user [#default_with]

In the order form, `default_with` receives `&User`. This callback ignores the user and reads `Timestamp::now()` for a phone order. Return a value the column can decode.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/5]{meta='title="src/admin/resources/products.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default_with)

## Time

Instants display in the request zone with an offset and submit as UTC RFC 3339. Wall times use `YYYY-MM-DDTHH:MM:SS` without an offset. Calendar dates use `YYYY-MM-DD`.

### Calendar days [#without_time]

`without_time` stores midnight UTC for an instant and local midnight for a civil date-time. A `civil::Date` always uses day-only entry.

[`without_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_time)

### Hours and minutes [#without_seconds]

`without_seconds` overrides the panel setting for this field and writes whole minutes.

[`without_seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_seconds)

### Visible seconds [#seconds]

`seconds` restores second entry when the panel hides it. Panels show seconds by default.

[`seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.seconds)

### Display time zone [#timezone]

Set `timezone` on the shipment field to use the warehouse's Chicago time for every user. The submitted instant stays in UTC.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/6]{meta='preview="A Shipped at picker showing November 15, 2026 at 10:05 in Chicago time, with the GMT-6 offset beside it."'}

An invalid IANA name, a repeated zone or a zone on a civil column stops boot.

[`timezone` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.timezone)

## Bounds

The picker guides selection and the server checks the same bounds on save.

### Earliest day [#min_date]

`min_date` includes the given day. This order field accepts 1 March 2024 onward. Instants use the picker zone, except day-only instants use UTC. The latest minimum wins.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/7]{meta='title="src/admin/resources/products.rs"'}

[`min_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.min_date)

### Latest day [#max_date]

`max_date` includes the final day. Repeating it keeps the earliest maximum.

[`max_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.max_date)

### After the server clock [#after_date]

In a product form, `after_date(Date::Now)` requires the sale to start after the instant of validation. Use `Date::Today` for a later calendar day in the picker zone.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/8]{meta='title="src/admin/resources/products.rs"'}

[`after_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after_date)

### Before the server clock [#before_date]

The order form uses `before_date(Date::Now)` to reject future orders and equality. `Date::Today` excludes the entire current day too.

[`before_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before_date)

### Later than another field [#after]

`after` compares with a compatible date field in the same form. Equal values fail.

[`after` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after)

### No earlier than another field [#after_or_equal]

To allow a sale to start and end together, put both pickers on the product form and apply `after_or_equal` to the end.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/9]{meta='title="src/admin/resources/products.rs"'}

[`after_or_equal` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.after_or_equal)

### Earlier than another field [#before]

Use `before` on the start when it must strictly precede the other field.

[`before` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before)

### No later than another field [#before_or_equal]

`before_or_equal` accepts the same moment or any earlier value.

[`before_or_equal` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.before_or_equal)

### Unavailable days [#disabled_dates]

The shipment calendar crosses out two holidays. The server rejects either date. Further `disabled_dates` calls add exclusions.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/10]{meta='title="src/admin/resources/products.rs"'}

[`disabled_dates` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.disabled_dates)

## Steps

The server checks each time component for divisibility by its step. A step outside its permitted range stops boot.

### Hour increments [#hours_step]

`hours_step` accepts 1 to 23. Hour and minute steps require whole minutes unless you set a seconds step too.

[`hours_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.hours_step)

### Minute increments [#minutes_step]

Set `minutes_step` between 1 and 59. A step of 15 offers sale starts on the quarter hour.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/11]{meta='title="src/admin/resources/products.rs"'}

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.minutes_step)

### Second increments [#seconds_step]

`seconds_step` shows seconds and accepts steps of 1 to 59. A step of 15 permits 0, 15, 30 and 45 seconds.

[`seconds_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.seconds_step)

## Calendar

Adjust navigation without changing the dates the form accepts.

### Starting weekday [#first_day_of_week]

`first_day_of_week` overrides the request locale. This order calendar starts each week on Monday.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/12]{meta='title="src/admin/resources/products.rs"'}

[`first_day_of_week` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.first_day_of_week)

### Empty calendar position [#default_focused_date]

`default_focused_date` opens an empty picker on the supplied date. It leaves the input empty.

[`default_focused_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.default_focused_date)

### Calendar after selection [#without_closing_on_date_selection]

The calendar closes when the user picks a day. `without_closing_on_date_selection` leaves it open.

[`without_closing_on_date_selection` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.without_closing_on_date_selection)

### Browser-native input [#native]

`native` gives the browser the date bounds and lets it draw the input. Custom calendar settings and the stepped list don't appear. The server still checks the rules.

[`native` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.native)

### Leading icon [#prefix_icon]

`prefix_icon` places an `Icon` between any leading text and the value.

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.prefix_icon)

### Trailing icon [#suffix_icon]

`suffix_icon` places an `Icon` between the value and any trailing text.

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateTimePicker.html#method.suffix_icon)

## Testing

With the opening `before_date` rule registered, this [test](../testing/forms.md) builds an order as staff. `ToSpan` supplies `24.hours()` for a placement time one day ahead. The test expects an error on `placed_at`.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/date_time_picker.rs#forms/date-time-picker/13]{meta='title="tests/orders.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)

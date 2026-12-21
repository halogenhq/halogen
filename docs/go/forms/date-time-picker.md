---
title: DateTimePicker and DatePicker
description: Choose a calendar day, a local wall time or an instant and validate it against the clock or another field.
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

Use `form.NewDateTimePicker` for the instant an order shipped. Use `form.NewDatePicker` for a birthday that falls on the same date everywhere.

## Usage

Shop rejects orders placed in the future and shipments that predate their orders.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/1]{meta='title="admin/orders.go"'}

**Binds to** `time.Time`, `date.Date` from `go.laravel.com/date` or a pointer to either. Go's `form.Moment` constraint rejects a string such as `o.Number` at compile time. Clearing a nullable field writes `nil`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.Default) | A value of the column's type | Start a create with a fixed value. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.DefaultFunc) | `func(context.Context) (V, error)` | Choose a value for the request. |
| [Calendar days](#without_time) | [`WithoutTime`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.WithoutTime) | None | Pick a calendar day. |
| [Hours and minutes](#without_seconds) | [`WithoutSeconds`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.WithoutSeconds) | None | Show hours and minutes. |
| [Visible seconds](#seconds) | [`Seconds`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.Seconds) | None | Show seconds. |
| [Display time zone](#timezone) | [`Timezone`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.Timezone), [`WithoutTimezone`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.WithoutTimezone) | `string`, or None | Show an instant in a zone, or pick a wall time. |
| [Earliest day](#min_date) | [`MinDate`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.MinDate) | `date.Date` | Set the earliest allowed day. |
| [Latest day](#max_date) | [`MaxDate`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.MaxDate) | `date.Date` | Set the latest allowed day. |
| [After the server clock](#after_date) | [`AfterDate`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.AfterDate) | `form.RelativeDate` | Require a future value. |
| [Before the server clock](#before_date) | [`BeforeDate`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.BeforeDate) | `form.RelativeDate` | Require a past value. |
| [Later than another field](#after) | [`After`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.After) | `*V` | Require a later value. |
| [No earlier than another field](#after_or_equal) | [`AfterOrEqual`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.AfterOrEqual) | `*V` | Allow equality at the start. |
| [Earlier than another field](#before) | [`Before`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.Before) | `*V` | Require an earlier value. |
| [No later than another field](#before_or_equal) | [`BeforeOrEqual`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.BeforeOrEqual) | `*V` | Allow equality at the end. |
| [Unavailable days](#disabled_dates) | [`DisabledDates`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.DisabledDates) | `...date.Date` | Exclude specific days. |
| [Hour increments](#hours_step) | [`HoursStep`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.HoursStep) | `int` | Set the hour interval. |
| [Minute increments](#minutes_step) | [`MinutesStep`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.MinutesStep) | `int` | Set the minute interval. |
| [Second increments](#seconds_step) | [`SecondsStep`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.SecondsStep) | `int` | Set the second interval. |
| [Starting weekday](#first_day_of_week) | [`FirstDayOfWeek`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.FirstDayOfWeek) | `time.Weekday` | Choose the first weekday. |
| [Empty calendar position](#default_focused_date) | [`DefaultFocusedDate`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.DefaultFocusedDate) | `date.Date` | Position an empty calendar. |
| [Calendar after selection](#without_closing_on_date_selection) | [`WithoutClosingOnDateSelection`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.WithoutClosingOnDateSelection) | None | Keep the calendar open. |
| [Browser-native input](#native) | [`Native`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.Native) | None | Use the browser's controls. |
| [Leading icon](#prefix_icon) | [`PrefixIcon`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.PrefixIcon) | `schema.Icon` | Show an icon before the value. |
| [Trailing icon](#suffix_icon) | [`SuffixIcon`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.SuffixIcon) | `schema.Icon` | Show an icon after the value. |

[Field basics](field-basics.md) covers labels, access and placement, and [Validation rules](validation-rules.md#date-comparisons) the messages of the date rules.

## Date-only selection [#datepicker]

`form.NewDatePicker` returns the same builder as `form.NewDateTimePicker` with `WithoutTime`. A `date.Date` field always picks a calendar day, sent as `YYYY-MM-DD`.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/3]{meta='title="admin/orders.go"'}

## Values

The Create form starts from the default, which also fills an omitted writable field on create. Edit shows the stored value.

### Initial value [#default]

`Default` takes a value of the column's Go type. A sale that begins on a calendar day starts at midnight UTC on Shop's `time.Time` column.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/4]{meta='title="admin/orders.go"'}

### Initial value from the user [#default_with]

A phone order can start with the time the team takes the call. `DefaultFunc` can also read the signed-in user from `ctx`. A field with both `Default` and `DefaultFunc` stops the boot.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/5]{meta='title="admin/orders.go"'}

## Time

An instant shows in the [request's time zone](../../panels/languages.md#time-zones) and travels back in UTC as RFC 3339. For a wall time on a `time.Time` column, use `WithoutTimezone`. It keeps the clock reading that the user sees, sends it without an offset and stores those components in UTC.

### Calendar days [#without_time]

With a `time.Time` column, the picker sends midnight UTC on the chosen date. Use `date.Date` when the column itself stores a day.

### Hours and minutes [#without_seconds]

`WithoutSeconds` hides seconds for the field even when the panel shows them. Set a minute step to require whole minutes on save.

### Visible seconds [#seconds]

`Seconds` shows the seconds when the panel's `FormDefaults` leave them out. A configured step takes precedence over this setting.

### Display time zone [#timezone]

Show the warehouse clock in Chicago and send the instant in UTC. `Timezone` takes an IANA name, and any other stops the boot. On a calendar column, the boot reports `the birthday picker shows a date, which no time zone shifts: drop Timezone`. A wall time from `WithoutTimezone` rules out `Timezone` too.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/6]{meta='title="admin/orders.go"'}

## Bounds

Calendar bounds include their endpoints. Relative rules compare against the server clock during validation. Field comparisons read the other field in the same form.

### Earliest day [#min_date]

For an instant, the day follows the picker's zone, and UTC for date-only entry. Shop can exclude orders from before opening day.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/7]{meta='title="admin/orders.go"'}

### Latest day [#max_date]

A sale ending on the last permitted day passes. Calling `MaxDate` again replaces the upper bound, as `MinDate` does for the lower bound.

### After the server clock [#after_date]

`AfterDate` takes `form.RelativeDateNow` for a later instant, or `form.RelativeDateToday` for a later calendar day in the picker's zone.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/8]{meta='title="admin/orders.go"'}

### Before the server clock [#before_date]

Shop uses `form.RelativeDateNow` for when an order was placed. A birthday before today takes `form.RelativeDateToday`.

### Later than another field [#after]

`After` takes the pointer to the earlier field. Equality fails, so the interval must have a positive length.

### No earlier than another field [#after_or_equal]

`AfterOrEqual` suits a sale whose end can coincide with its start.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/9]{meta='title="admin/orders.go"'}

### Earlier than another field [#before]

Put `Before` on the start field when you want the error there, and pass it the end field.

### No later than another field [#before_or_equal]

`BeforeOrEqual` on the start allows both endpoints to hold the same value.

### Unavailable days [#disabled_dates]

`DisabledDates` blocks public holidays in the calendar and on save. Repeated calls add days.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/10]{meta='title="admin/orders.go"'}

## Steps

Steps affect both the choices and the server's validation. An hour or minute step requires whole minutes unless you also set a seconds step.

### Hour increments [#hours_step]

`HoursStep` takes a divisor from 1 to 23. A step of 6 permits hours 0, 6, 12 and 18.

### Minute increments [#minutes_step]

Start a sale on the quarter hour. The minute must be divisible by the step. An invalid step fails the boot, such as `the picker's minutes step is 60, which isn't from 1 to 59`.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/11]{meta='title="admin/orders.go"'}

### Second increments [#seconds_step]

`SecondsStep` takes a step from 1 to 59, shows seconds and requires them to be divisible by the step.

## Calendar

Choose how the calendar opens and where it places the first day of each week.

### Starting weekday [#first_day_of_week]

`FirstDayOfWeek` overrides the locale's starting day to match the warehouse week. A day outside 0 to 6 stops the boot.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/12]{meta='title="admin/orders.go"'}

### Empty calendar position [#default_focused_date]

`DefaultFocusedDate` opens an empty calendar on a particular day and leaves the value empty. Use `Default` to supply a value.

### Calendar after selection [#without_closing_on_date_selection]

A click on a day closes the calendar. `WithoutClosingOnDateSelection` keeps it open, for users who compare nearby dates or pick a time next.

### Browser-native input [#native]

With `Native`, the browser supplies the input and receives the bounds. Halogen still validates the submission, including steps and excluded days.

### Leading icon [#prefix_icon]

`PrefixIcon(schema.IconCalendar)` marks a calendar field. The icon sits outside the editable value.

### Trailing icon [#suffix_icon]

`SuffixIcon(schema.IconTruck)` tells shipping apart from placement. The picker reserves room for the trailing icon.

## Testing

An order placed tomorrow must fail on `placed_at`. Send all the other required values with the request. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/date-time-picker/tests/orders_test.go#forms/date-time-picker/13]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)

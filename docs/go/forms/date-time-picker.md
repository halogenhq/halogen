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

**Binds to** `time.Time`, `date.Date` from `go.laravel.com/date` or pointers to either. Go's `form.Moment` constraint rejects a string such as `o.Number`. Clear a nullable field to write `nil`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.Default) | `any` | Start a create with a fixed value. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.DefaultFunc) | `func(context.Context) (V, error)` | Choose a value for this request. |
| [Calendar days](#without_time) | [`WithoutTime`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.WithoutTime) | none | Pick a calendar day. |
| [Hours and minutes](#without_seconds) | [`WithoutSeconds`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.WithoutSeconds) | none | Show hours and minutes. |
| [Visible seconds](#seconds) | [`Seconds`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.Seconds) | none | Restore seconds. |
| [Display time zone](#timezone) | [`Timezone`, `WithoutTimezone`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.Timezone) | `string for Timezone` | Control time zone conversion. |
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
| [Calendar after selection](#without_closing_on_date_selection) | [`WithoutClosingOnDateSelection`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.WithoutClosingOnDateSelection) | none | Keep the calendar open. |
| [Browser-native input](#native) | [`Native`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.Native) | none | Use browser controls. |
| [Leading icon](#prefix_icon) | [`PrefixIcon`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.PrefixIcon) | `schema.Icon` | Show an icon before the value. |
| [Trailing icon](#suffix_icon) | [`SuffixIcon`](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.SuffixIcon) | `schema.Icon` | Show an icon after the value. |

See [Field basics](field-basics.md) for labels, access and placement.

## Date-only selection [#datepicker]

`form.NewDatePicker` returns the same builder as `form.NewDateTimePicker` with `WithoutTime`. A `date.Date` field always uses a calendar day, sent as `YYYY-MM-DD`.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/3]{meta='title="admin/orders.go"'}

## Values

The create form takes its value from the default. The same default fills an omitted writable field on create. Edit shows the stored value.

### Initial value [#default]

Supply the column's Go type. A sale that begins on a calendar day uses midnight UTC on Shop's `time.Time` column.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/4]{meta='title="admin/orders.go"'}

### Initial value from the user [#default_with]

A phone order can start with the time the team takes the call. The callback can also read the signed-in user from `ctx`.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/5]{meta='title="admin/orders.go"'}

## Time

An instant displays in the [request's time zone](../panels/time-zones.md) and travels back in UTC as RFC 3339. For a wall time on a `time.Time` column, use `WithoutTimezone`. It preserves the displayed clock reading, sends it without an offset and stores those components in UTC.

### Calendar days [#without_time]

With a `time.Time` column, the picker sends midnight UTC on the chosen date. Use `date.Date` when the column itself stores a day.

### Hours and minutes [#without_seconds]

Hide seconds for a field even if the panel displays them. Set a minute step to require whole minutes on save.

### Visible seconds [#seconds]

Show the seconds segment when the panel omits it. A configured step takes precedence over this display setting.

### Display time zone [#timezone]

Show the warehouse clock in Chicago and send the instant in UTC. Use an IANA name. For a calendar column, boot reports `the birthday picker shows a date, which no time zone shifts: drop Timezone`. A wall time also rules out `Timezone`.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/6]{meta='title="admin/orders.go"'}

## Bounds

Calendar bounds include their endpoints. Relative rules compare against the server clock during validation. Field comparisons use the other field in the same form.

### Earliest day [#min_date]

For an instant the day follows the picker's zone. Use UTC for date-only entry. Shop can exclude orders from before opening day.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/7]{meta='title="admin/orders.go"'}

### Latest day [#max_date]

A sale ending on the last permitted day passes. Calling `MaxDate` again replaces the upper bound, as `MinDate` does for the lower bound.

### After the server clock [#after_date]

Use `form.RelativeDateNow` for a later instant or `form.RelativeDateToday` for a later calendar day in the display zone.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/8]{meta='title="admin/orders.go"'}

### Before the server clock [#before_date]

Shop uses `form.RelativeDateNow` for placement. For a birthday before today use `form.RelativeDateToday`.

### Later than another field [#after]

Pass the pointer to the earlier field. Equality fails, so the interval must have positive length.

### No earlier than another field [#after_or_equal]

Use this for a sale whose end can coincide with its start.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/9]{meta='title="admin/orders.go"'}

### Earlier than another field [#before]

Put the rule on the start field when you want the error there. Pass the end field as the argument.

### No later than another field [#before_or_equal]

Use this on the start when both endpoints can have the same value.

### Unavailable days [#disabled_dates]

Block public holidays in the calendar and on save. Repeated calls add days.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/10]{meta='title="admin/orders.go"'}

## Steps

Steps affect both the choices and server validation. An hour or minute step requires whole minutes unless you also set a seconds step.

### Hour increments [#hours_step]

Use a divisor from 1 to 23. A step of 6 permits hours 0, 6, 12 and 18.

### Minute increments [#minutes_step]

Start a sale on the quarter hour. The minute must be divisible by the step. An invalid step fails boot, for example `the picker's minutes step is 60, which isn't from 1 to 59`.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/11]{meta='title="admin/orders.go"'}

### Second increments [#seconds_step]

A step from 1 to 59 exposes seconds and requires them to be divisible by that step.

## Calendar

Choose how the calendar opens and where it places the first day of each week.

### Starting weekday [#first_day_of_week]

Override the locale's starting day to match the warehouse week.

::include[../../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/12]{meta='title="admin/orders.go"'}

### Empty calendar position [#default_focused_date]

Open on a particular day while leaving the value empty. Use `Default` to supply a value.

### Calendar after selection [#without_closing_on_date_selection]

By default a click on a day closes the calendar. Keep it open if users need to compare nearby dates.

### Browser-native input [#native]

The browser supplies the input and receives the bounds. Halogen still validates the submission, including steps and excluded days.

### Leading icon [#prefix_icon]

Use `PrefixIcon(schema.IconCalendar)` to mark a calendar field. The icon sits outside the editable value.

### Trailing icon [#suffix_icon]

Use `SuffixIcon(schema.IconTruck)` to distinguish shipping from placement. The picker reserves room for the trailing icon.

## Testing

An order placed tomorrow must fail on `placed_at`. Send all the other required values with the request.

::include[../../../go/examples/shop/docs/forms/date-time-picker/tests/orders_test.go#forms/date-time-picker/13]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Control who sees and changes a field](field-authorization.md)
- Testing: [Test forms](../testing/forms.md)

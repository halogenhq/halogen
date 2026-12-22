---
title: Date & Time Picker
description: Let your team pick a date, a time of day or both.
type: reference
related:
  - forms/date-range-picker
  - forms/validation
  - forms/conditional-fields
  - tables/filters
filament: DateTimePicker
api:
  rust: halogen::form::DateTimePicker
  go: halogenhq.dev/halogen/form.DateTimePicker
---

## Introduction

A date and time picker lets your team type a date and time or choose the date from a calendar:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/1]{meta='title="src/admin/resources/orders.rs" preview="An open calendar under the Shipped at input, with 15 November 2026 chosen."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/1]{meta='title="admin/orders.go"'}

:::rust
Bind the picker to a `Timestamp`, `civil::Date` or `civil::DateTime` column, or to an `Option` of one.
:::

:::go
Bind the picker to a `time.Time` or `date.Date` field, or to a pointer to one.
:::

The picker shows a moment in the user's time zone, with its offset beside the time. The form always submits it in UTC, so two people in different places save the same moment.

If the user chooses a date without a time, Halogen fills in midnight. If they clear the input, a nullable column saves `null`.

Like every field, a picker has methods for its [label, help and required mark](fields.md).

For a start and an end, use a [date range picker](date-range-picker.md).

## Picking a date without a time [#date-picker]

For a birthday or a due date, use :rust[`DatePicker::new`]:go[`form.NewDatePicker`]. It returns the same picker without the time:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/3]{meta='title="src/admin/resources/customers.rs" preview="A Birthday input holding 04/12/1988, with help text and no time."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/3]{meta='title="admin/customers.go"'}

You may also call the :rust[`without_time`]:go[`WithoutTime`] method on a date and time picker:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/without-time]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/without-time]{meta='title="admin/products.go"'}

If the column holds a moment, Halogen saves midnight UTC of the chosen date. The date then reads the same in every time zone. A date column never shows a time, so you don't need this method there.

## Hiding the seconds

By default, the time includes seconds. You may leave them out using the :rust[`without_seconds`]:go[`WithoutSeconds`] method. Any time the user chooses is then saved with zero seconds:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/without-seconds]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at input whose time reads 04:05 PM, without seconds."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/without-seconds]{meta='title="admin/orders.go"'}

If your [panel's defaults](fields.md#setting-panel-defaults) hide the seconds everywhere, you may show them on one picker using :rust[`seconds`]:go[`Seconds`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/seconds]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/seconds]{meta='title="admin/orders.go"'}

## Working with time zones

### Choosing a time zone [#timezone]

Sometimes the time belongs to a place rather than to the person reading it. You may show it on that place's clock by passing an IANA name to the :rust[`timezone`]:go[`Timezone`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/6]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at input showing 10:05 AM beside the offset GMT-6."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/6]{meta='title="admin/orders.go"'}

The form still submits the moment in UTC. If the name isn't a known time zone, the panel fails to start. :rust[The same happens if the column holds a date alone or a local time.]:go[The same happens if the field holds a date alone or a local time.]

### Keeping a local time

An appointment at 10 am should stay at 10 am, whatever the reader's time zone. :rust[For this, bind the picker to a `civil::DateTime` column:]:go[For this, use the `WithoutTimezone` method on a `time.Time` field:]

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/wall-time]{meta='title="src/admin/actions/pickups.rs" preview="A Collect at input holding 10:00 AM on 20 November 2026, with no offset beside it."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/wall-time]{meta='title="admin/pickups.go"'}

:rust[Halogen submits and saves the date and time as they read, without converting them.]:go[Halogen doesn't convert the time. It stores 10 am as 10 am UTC in the field.]

## Limiting the dates

You may set the earliest and latest dates using :rust[`min_date` and `max_date`]:go[`MinDate` and `MaxDate`]. Both dates are included, and the calendar doesn't offer any others:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/7]{meta='title="src/admin/resources/products.rs" preview="A calendar for November 2026 that offers no day of December and no other month."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/7]{meta='title="admin/products.go"'}

If some days in between aren't available, pass them to the :rust[`disabled_dates`]:go[`DisabledDates`] method. The calendar crosses them out:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/10]{meta='title="src/admin/resources/orders.rs" preview="A calendar for December 2026 with 25 December and 1 January crossed out."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/10]{meta='title="admin/orders.go"'}

The server checks all of these limits too. If the picker shows a time, each day starts at midnight in the time zone it shows.

### Comparing with today or now

The :rust[`after_date`]:go[`AfterDate`] method requires a date later than today or a time later than now. The server checks it when the user saves the form:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/8]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/8]{meta='title="admin/products.go"'}

To accept only the past, use :rust[`before_date`]:go[`BeforeDate`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/before-date]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/before-date]{meta='title="admin/orders.go"'}

:rust[`Date::Now`]:go[`form.RelativeDateNow`] compares the exact moment, and :rust[`Date::Today`]:go[`form.RelativeDateToday`] compares whole days. With :rust[`Date::Today`]:go[`form.RelativeDateToday`], both methods refuse any time today.

If the picker has no time, today counts as earlier than now, because the day has already begun.

### Comparing with another picker

You may compare a picker with another field of the same form. Here a sale can't end before it starts, but it may end at the same moment:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/9]{meta='title="admin/products.go"'}

If the two can't be equal, use :rust[`after`]:go[`After`]. For the opposite direction, use :rust[`before` or `before_or_equal`]:go[`Before` or `BeforeOrEqual`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/before]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/before]{meta='title="admin/products.go"'}

The error appears on the field that has the method. Compare a date with a date and a moment with a moment.

## Choosing times at intervals

You may offer only some times using :rust[`minutes_step`]:go[`MinutesStep`]. The time becomes a list of the times your team may choose:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/11]{meta='title="src/admin/resources/products.rs" preview="An open list of times every 15 minutes, starting at 12:00 AM."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/11]{meta='title="admin/products.go"'}

If the hours have a step of their own, use :rust[`hours_step`]:go[`HoursStep`]. This picker offers midnight, 12:30 am, 2 am, 2:30 am and so on:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/hours-step]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/hours-step]{meta='title="admin/orders.go"'}

You may also limit the seconds using :rust[`seconds_step`]:go[`SecondsStep`]. The list would be too long here, so the user types the time and the server checks it:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/seconds-step]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/seconds-step]{meta='title="admin/orders.go"'}

The hour must be a multiple of its step, and so must the minutes and seconds. An hour's step goes from 1 to 23. The other two go from 1 to 59.

With a step for the hours or minutes, the time has no seconds, even if you call :rust[`seconds`]:go[`Seconds`]. To choose seconds as well, give them a step too.

## Adjusting the calendar

### Changing the first day of the week

The calendar's weeks start on the day that is usual in your panel's [date format](../panels/languages.md#write-numbers-in-the-readers-locale). If your team plans from Monday to Sunday, use :rust[`first_day_of_week`]:go[`FirstDayOfWeek`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/12]{meta='title="src/admin/resources/orders.rs" preview="A calendar for November 2026 whose weeks start on Monday."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/12]{meta='title="admin/orders.go"'}

### Choosing where the calendar opens

An empty picker opens on today. If the date is likely to be months away, you may open it elsewhere using :rust[`default_focused_date`]:go[`DefaultFocusedDate`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/focused-date]{meta='title="src/admin/resources/products.rs" preview="An empty Sale starts at input whose calendar opens on 27 November 2026."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/focused-date]{meta='title="admin/products.go"'}

This only moves the calendar. The field stays empty until the user chooses a date.

### Keeping the calendar open

By default, the calendar closes when the user chooses a date. You may keep it open using :rust[`without_closing_on_date_selection`]:go[`WithoutClosingOnDateSelection`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/without-closing]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/without-closing]{meta='title="admin/orders.go"'}

## Adding an icon

You may show an icon before the date using :rust[`prefix_icon`]:go[`PrefixIcon`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/prefix-icon]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at input with a truck before the date."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/prefix-icon]{meta='title="admin/orders.go"'}

To put it after the date, use :rust[`suffix_icon`]:go[`SuffixIcon`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/suffix-icon]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at input with a truck between the date and the calendar button."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/suffix-icon]{meta='title="admin/orders.go"'}

## Using the browser's picker

If you prefer the date input that comes with the browser or phone, use the :rust[`native`]:go[`Native`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/native]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at input drawn by the browser, with the date and time in one box."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/native]{meta='title="admin/orders.go"'}

The browser follows the earliest and latest dates. It doesn't cross out disabled dates, list the stepped times or follow the calendar methods above. The server still checks disabled dates and steps.

## Setting a default value

You may fill in the date on the create page using the :rust[`default`]:go[`Default`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/4]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/4]{meta='title="admin/products.go"'}

If the value isn't known until someone opens the form, pass a function to :rust[`default_with`]:go[`DefaultFunc`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker.rs#forms/date-time-picker/5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/5]{meta='title="admin/orders.go"'}

[Defaults](fields.md#setting-a-default) only apply when creating a record.

## Picking a time of day [#time-picker]

When there is no date at all, use a time picker. A time of day has no time zone, so everyone sees the same time:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-1]{meta='title="src/admin/resources/orders.rs" preview="A Deliver after input holding 06:30:00 PM, with help text below."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-1]{meta='title="admin/orders.go"'}

:rust[Bind it to a `civil::Time` column.]:go[Bind it to a `string` or `*string` field. Halogen saves the time as text such as `18:30:00`.]

### Setting the opening hours

The :rust[`min_time` and `max_time`]:go[`MinTime` and `MaxTime`] methods set the earliest and latest times, and both are included. Combined with :rust[`minutes_step`]:go[`MinutesStep`], they give your team a short list:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-bounds]{meta='title="src/admin/resources/orders.rs" preview="An open list of times every 30 minutes, starting at 08:00 AM."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-bounds]{meta='title="admin/orders.go"'}

The step goes from 1 to 59, and every time is in whole minutes. You may also use the step alone, which lists the whole day:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-6]{meta='title="admin/orders.go"'}

### Hiding the time's seconds

A time picker also shows seconds by default. You may leave them out using :rust[`without_seconds`]:go[`WithoutSeconds`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-4]{meta='title="src/admin/resources/orders.rs" preview="A Deliver after input whose time reads 06:30 PM, without seconds."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-4]{meta='title="admin/orders.go"'}

As with a date, :rust[`seconds`]:go[`Seconds`] shows them again when your panel's defaults hide them:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-5]{meta='title="admin/orders.go"'}

### Using the browser's time input

You may use the time input that comes with the browser or phone using :rust[`native`]:go[`Native`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-7]{meta='title="src/admin/resources/orders.rs" preview="A Deliver after input drawn by the browser, holding 18:30."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-7]{meta='title="admin/orders.go"'}

### Setting a default time

You may start the create page with a time using :rust[`default`]:go[`Default`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-3]{meta='title="src/admin/resources/orders.rs" preview="A Deliver after input filled with 05:00:00 PM on the create page."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-3]{meta='title="admin/orders.go"'}

If the starting time depends on who opens the form, pass a function to :rust[`default_with`]:go[`DefaultFunc`].

## Available methods

The pickers also have the [methods fields share](fields.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Date and time | `DateTimePicker::new` | `NewDateTimePicker` | Pick a date and a time. |
| Date alone | `DatePicker::new`, `without_time` | `NewDatePicker`, `WithoutTime` | Pick a date without a time. |
| Seconds | `without_seconds`, `seconds` | `WithoutSeconds`, `Seconds` | Hide the seconds, or show them again. |
| Time zone | `timezone` | `Timezone` | Show the moment on another clock. |
| Local time | A `civil::DateTime` column | `WithoutTimezone` | Keep the time as it reads everywhere. |
| Dates | `min_date`, `max_date`, `disabled_dates` | `MinDate`, `MaxDate`, `DisabledDates` | Limit the dates on offer. |
| Relative dates | `after_date`, `before_date` | `AfterDate`, `BeforeDate` | Compare with today or now. |
| Other pickers | `after`, `after_or_equal`, `before`, `before_or_equal` | `After`, `AfterOrEqual`, `Before`, `BeforeOrEqual` | Compare with another field. |
| Intervals | `hours_step`, `minutes_step`, `seconds_step` | `HoursStep`, `MinutesStep`, `SecondsStep` | Accept only multiples of a step. |
| First weekday | `first_day_of_week` | `FirstDayOfWeek` | Choose the calendar's first column. |
| Opening date | `default_focused_date` | `DefaultFocusedDate` | Choose where an empty calendar opens. |
| Closing | `without_closing_on_date_selection` | `WithoutClosingOnDateSelection` | Keep the calendar open after a choice. |
| Icons | `prefix_icon`, `suffix_icon` | `PrefixIcon`, `SuffixIcon` | Show an icon before or after the date. |
| Browser input | `native` | `Native` | Use the browser's own picker. |
| Initial value | `default`, `default_with` | `Default`, `DefaultFunc` | Prefill the create page. |

A time picker has these methods of its own:

| Option | Rust | Go | Does |
|---|---|---|---|
| Time of day | `TimePicker::new` | `NewTimePicker` | Pick a time without a date. |
| Seconds | `without_seconds`, `seconds` | `WithoutSeconds`, `Seconds` | Hide the seconds, or show them again. |
| Times | `min_time`, `max_time` | `MinTime`, `MaxTime` | Set the earliest and latest times. |
| Interval | `minutes_step` | `MinutesStep` | List a time every few minutes. |
| Browser input | `native` | `Native` | Use the browser's own input. |
| Initial value | `default`, `default_with` | `Default`, `DefaultFunc` | Prefill the create page. |

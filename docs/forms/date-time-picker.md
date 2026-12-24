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

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/1]{meta='title="src/admin/resources/orders.rs" preview="An open calendar under the Shipped at input, with 15 November 2026 chosen."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/1]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Bind the picker to a `Timestamp`, `civil::Date` or `civil::DateTime` column, or to an `Option` of one.
:::

:::go
Bind the picker to a `time.Time` or `date.Date` field, or to a pointer to one.
:::

:::php
Your model must cast the column to `datetime` or `date`, or to the immutable form of one.
:::

The picker shows a moment in the user's time zone, with its offset beside the time. The form always submits it in UTC, so two people in different places save the same moment. When several inputs beside each other share a zone, the form shows it once, after the last of them.

If the user chooses a date without a time, Halogen fills in midnight. If they clear the input, a nullable column saves `null`.

Like every field, a picker has methods for its [label, help and required mark](fields.md).

For a start and an end, use a [date range picker](date-range-picker.md).

## Picking a date without a time [#date-picker]

For a birthday or a due date, use :rust[`DatePicker::new`]:go[`form.NewDatePicker`]:php[`DatePicker::make`]. It returns the same picker without the time:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/3]{meta='title="src/admin/resources/customers.rs" preview="A Birthday input holding 04/12/1988, with help text and no time."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/3]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/3]{meta='title="app/Admin/CustomerResource.php"'}

In the calendar, your team picks the month and the year from their own lists. The list of years runs ten years either way of the one shown, or from the [earliest date to the latest](#limiting-the-dates) if you set both. While the input is empty, it shows the format to type, such as `MM/DD/YYYY`.

You may also call the :rust[`without_time`]:go[`WithoutTime`]:php[`withoutTime`] method on a date and time picker:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/without-time]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/without-time]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/without-time]{meta='title="app/Admin/ProductResource.php"'}

If the column holds a moment, Halogen saves midnight UTC of the chosen date. The date then reads the same in every time zone. A date column never shows a time, so you don't need this method there.

## Hiding the seconds

By default, the time includes seconds. You may leave them out using the :rust[`without_seconds`]:go[`WithoutSeconds`]:php[`withoutSeconds`] method. Any time the user chooses is then saved with zero seconds:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/without-seconds]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at input whose time reads 04:05 PM, without seconds."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/without-seconds]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/without-seconds]{meta='title="app/Admin/OrderResource.php"'}

If your [panel's defaults](fields.md#setting-panel-defaults) hide the seconds everywhere, you may show them on one picker using :rust[`seconds`]:go[`Seconds`]:php[`seconds`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/seconds]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/seconds]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/seconds]{meta='title="app/Admin/OrderResource.php"'}

## Working with time zones

### Choosing a time zone [#timezone]

Sometimes the time belongs to a place rather than to the person reading it. You may show it on that place's clock by passing an IANA name to the :rust[`timezone`]:go[`Timezone`]:php[`timezone`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/6]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at input showing 10:05 AM beside the offset GMT-6."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/6]{meta='title="app/Admin/OrderResource.php"'}

The form still submits the moment in UTC. If the name isn't a known time zone, the panel fails to start. :rust[The same happens if the column holds a date alone or a local time.]:go[The same happens if the field holds a date alone or a local time.]:php[The same happens if the column holds a date alone.]

### Keeping a local time

An appointment at 10 am should stay at 10 am, whatever the reader's time zone. :rust[For this, bind the picker to a `civil::DateTime` column:]:go[For this, use the `WithoutTimezone` method on a `time.Time` field:]:php[For this, use the `withoutTimezone` method:]

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/wall-time]{meta='title="src/admin/actions/pickups.rs" preview="A Collect at input holding 10:00 AM on 20 November 2026, with no offset beside it."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/wall-time]{meta='title="admin/pickups.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/wall-time]{meta='title="app/Admin/Actions/Pickups.php"'}

:rust[Halogen submits and saves the date and time as they read, without converting them.]:go[Halogen doesn't convert the time. It stores 10 am as 10 am UTC in the field.]:php[Halogen submits and saves the date and time as they read, without converting them.]

## Limiting the dates

You may set the earliest and latest dates using :rust[`min_date` and `max_date`]:go[`MinDate` and `MaxDate`]:php[`minDate` and `maxDate`]. Both dates are included, and the calendar doesn't offer any others:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/7]{meta='title="src/admin/resources/products.rs" preview="A calendar for November 2026 that offers no day of December and no other month."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/7]{meta='title="app/Admin/ProductResource.php"'}

If some days in between aren't available, pass them to the :rust[`disabled_dates`]:go[`DisabledDates`]:php[`disabledDates`] method. The calendar crosses them out:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/10]{meta='title="src/admin/resources/orders.rs" preview="A calendar for December 2026 with 25 December and 1 January crossed out."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/10]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/10]{meta='title="app/Admin/OrderResource.php"'}

The server checks all of these limits too. If the picker shows a time, each day starts at midnight in the time zone it shows.

### Comparing with today or now

The :rust[`after_date`]:go[`AfterDate`]:php[`afterDate`] method requires a date later than today or a time later than now. The server checks it when the user saves the form:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/8]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/8]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/8]{meta='title="app/Admin/ProductResource.php"'}

To accept only the past, use :rust[`before_date`]:go[`BeforeDate`]:php[`beforeDate`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/before-date]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/before-date]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/before-date]{meta='title="app/Admin/OrderResource.php"'}

:rust[`Date::Now`]:go[`form.RelativeDateNow`]:php[`RelativeDate::Now`] compares the exact moment, and :rust[`Date::Today`]:go[`form.RelativeDateToday`]:php[`RelativeDate::Today`] compares whole days. With :rust[`Date::Today`]:go[`form.RelativeDateToday`]:php[`RelativeDate::Today`], both methods refuse any time today.

If the picker has no time, today counts as earlier than now, because the day has already begun.

### Comparing with another picker

You may compare a picker with another field of the same form. Here a sale can't end before it starts, but it may end at the same moment:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/9]{meta='title="app/Admin/ProductResource.php"'}

If the two can't be equal, use :rust[`after`]:go[`After`]:php[`after`]. For the opposite direction, use :rust[`before` or `before_or_equal`]:go[`Before` or `BeforeOrEqual`]:php[`before` or `beforeOrEqual`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/before]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/before]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/before]{meta='title="app/Admin/ProductResource.php"'}

The error appears on the field that has the method. Compare a date with a date and a moment with a moment.

## Choosing times at intervals

You may offer only some times using :rust[`minutes_step`]:go[`MinutesStep`]:php[`minutesStep`]. The time becomes a list of the times your team may choose:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/11]{meta='title="src/admin/resources/products.rs" preview="An open list of times every 15 minutes, starting at 12:00 AM."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/11]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/11]{meta='title="app/Admin/ProductResource.php"'}

The step goes from 1 to 59, and the list starts again with each hour.

A time from the list has no seconds, even if you call :rust[`seconds`]:go[`Seconds`]:php[`seconds`].

## Adjusting the calendar

The calendar's weeks start on the day that is usual in your panel's [date format](../panels/languages.md#write-numbers-in-the-readers-locale). If your team plans from Monday to Sunday, use :rust[`first_day_of_week`]:go[`FirstDayOfWeek`]:php[`firstDayOfWeek`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/12]{meta='title="src/admin/resources/orders.rs" preview="A calendar for November 2026 whose weeks start on Monday."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/12]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/12]{meta='title="app/Admin/OrderResource.php"'}

## Adding an icon

You may show an icon before the date using :rust[`prefix_icon`]:go[`PrefixIcon`]:php[`prefixIcon`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/prefix-icon]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at input with a truck before the date."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/prefix-icon]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/prefix-icon]{meta='title="app/Admin/OrderResource.php"'}

To put it after the date, use :rust[`suffix_icon`]:go[`SuffixIcon`]:php[`suffixIcon`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/suffix-icon]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at input with a truck between the date and the calendar button."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/suffix-icon]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/suffix-icon]{meta='title="app/Admin/OrderResource.php"'}

## Using the browser's picker

If you prefer the date input that comes with the browser or phone, use the :rust[`native`]:go[`Native`]:php[`native`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/native]{meta='title="src/admin/resources/orders.rs" preview="A Shipped at input drawn by the browser, with the date and time in one box."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/native]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/native]{meta='title="app/Admin/OrderResource.php"'}

The browser follows the earliest and latest dates. It doesn't cross out disabled dates, list the stepped times or follow the calendar methods above. The server still checks disabled dates and steps.

## Setting a default value

You may fill in the date on the create page using the :rust[`default`]:go[`Default`]:php[`default`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/4]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/4]{meta='title="app/Admin/ProductResource.php"'}

If the value isn't known until someone opens the form, pass a function to :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/mod.rs#forms/date-time-picker/5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/admin/orders.go#forms/date-time-picker/5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/5]{meta='title="app/Admin/OrderResource.php"'}

[Defaults](fields.md#setting-a-default) only apply when creating a record.

## Picking a time of day [#time-picker]

When there is no date at all, use a time picker. A time of day has no time zone, so everyone sees the same time:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-1]{meta='title="src/admin/resources/orders.rs" preview="A Deliver after input holding 06:30:00 PM, with help text below."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/time-picker-1]{meta='title="app/Admin/OrderResource.php"'}

:rust[Bind it to a `civil::Time` column.]:go[Bind it to a `string` or `*string` field. Halogen saves the time as text such as `18:30:00`.]:php[Bind it to a time or text column. Halogen saves the time as text such as `18:30:00`.]

### Setting the opening hours

The :rust[`min_time` and `max_time`]:go[`MinTime` and `MaxTime`]:php[`minTime` and `maxTime`] methods set the earliest and latest times, and both are included. Combined with :rust[`minutes_step`]:go[`MinutesStep`]:php[`minutesStep`], they give your team a short list:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-bounds]{meta='title="src/admin/resources/orders.rs" preview="An open list of times every 30 minutes, starting at 08:00 AM."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-bounds]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/time-picker-bounds]{meta='title="app/Admin/OrderResource.php"'}

The step goes from 1 to 59, and every time is in whole minutes. You may also use the step alone, which lists the whole day:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-6]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/time-picker-6]{meta='title="app/Admin/OrderResource.php"'}

### Hiding the time's seconds

A time picker also shows seconds by default. You may leave them out using :rust[`without_seconds`]:go[`WithoutSeconds`]:php[`withoutSeconds`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-4]{meta='title="src/admin/resources/orders.rs" preview="A Deliver after input whose time reads 06:30 PM, without seconds."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/time-picker-4]{meta='title="app/Admin/OrderResource.php"'}

As with a date, :rust[`seconds`]:go[`Seconds`]:php[`seconds`] shows them again when your panel's defaults hide them:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-5]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/time-picker-5]{meta='title="app/Admin/OrderResource.php"'}

### Using the browser's time input

You may use the time input that comes with the browser or phone using :rust[`native`]:go[`Native`]:php[`native`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-7]{meta='title="src/admin/resources/orders.rs" preview="A Deliver after input drawn by the browser, holding 18:30."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/time-picker-7]{meta='title="app/Admin/OrderResource.php"'}

### Setting a default time

You may start the create page with a time using :rust[`default`]:go[`Default`]:php[`default`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/time_picker.rs#forms/date-time-picker/time-picker-3]{meta='title="src/admin/resources/orders.rs" preview="A Deliver after input filled with 05:00:00 PM on the create page."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/time-picker/admin/orders.go#forms/date-time-picker/time-picker-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/date-time-picker.php#forms/date-time-picker/time-picker-3]{meta='title="app/Admin/OrderResource.php"'}

If the starting time depends on who opens the form, pass a function to :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`].

## Available methods

The pickers also have the [methods fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Date and time | `DateTimePicker::new` | `NewDateTimePicker` | `DateTimePicker::make` | Pick a date and a time. |
| Date alone | `DatePicker::new`, `without_time` | `NewDatePicker`, `WithoutTime` | `DatePicker::make`, `withoutTime` | Pick a date without a time. |
| Seconds | `without_seconds`, `seconds` | `WithoutSeconds`, `Seconds` | `withoutSeconds`, `seconds` | Hide the seconds, or show them again. |
| Time zone | `timezone` | `Timezone` | `timezone` | Show the moment on another clock. |
| Local time | A `civil::DateTime` column | `WithoutTimezone` | `withoutTimezone` | Keep the time as it reads everywhere. |
| Dates | `min_date`, `max_date`, `disabled_dates` | `MinDate`, `MaxDate`, `DisabledDates` | `minDate`, `maxDate`, `disabledDates` | Limit the dates on offer. |
| Relative dates | `after_date`, `before_date` | `AfterDate`, `BeforeDate` | `afterDate`, `beforeDate` | Compare with today or now. |
| Other pickers | `after`, `after_or_equal`, `before`, `before_or_equal` | `After`, `AfterOrEqual`, `Before`, `BeforeOrEqual` | `after`, `afterOrEqual`, `before`, `beforeOrEqual` | Compare with another field. |
| Intervals | `minutes_step` | `MinutesStep` | `minutesStep` | Offer the times at a step of minutes. |
| First weekday | `first_day_of_week` | `FirstDayOfWeek` | `firstDayOfWeek` | Choose the calendar's first column. |
| Icons | `prefix_icon`, `suffix_icon` | `PrefixIcon`, `SuffixIcon` | `prefixIcon`, `suffixIcon` | Show an icon before or after the date. |
| Browser input | `native` | `Native` | `native` | Use the browser's own picker. |
| Initial value | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Prefill the create page. |

A time picker has these methods of its own:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Time of day | `TimePicker::new` | `NewTimePicker` | `TimePicker::make` | Pick a time without a date. |
| Seconds | `without_seconds`, `seconds` | `WithoutSeconds`, `Seconds` | `withoutSeconds`, `seconds` | Hide the seconds, or show them again. |
| Times | `min_time`, `max_time` | `MinTime`, `MaxTime` | `minTime`, `maxTime` | Set the earliest and latest times. |
| Interval | `minutes_step` | `MinutesStep` | `minutesStep` | List a time every few minutes. |
| Browser input | `native` | `Native` | `native` | Use the browser's own input. |
| Initial value | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Prefill the create page. |

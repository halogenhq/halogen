---
title: Date Range Picker
description: Let your team choose a start and an end from one calendar.
type: reference
related:
  - forms/date-time-picker
  - forms/conditional-fields
  - forms/validation
filament: DateRangePicker
api:
  rust: halogen::form::DateRangePicker
  go: halogenhq.dev/halogen/form.DateRangePicker
---

## Introduction

A date range picker fills two columns from one calendar. :rust[Pass the start column and then the end column to `DateRangePicker::new`:]:go[Pass a pointer to the start field and then the end field to `form.NewDateRangePicker`:]

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-1]{meta='title="src/admin/resources/products.rs" preview="A calendar under the Sale starts at and Sale ends at inputs, with 27 to 30 November 2026 chosen."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-1]{meta='title="admin/products.go"'}

The user picks the start and then the end. Each end also has an input of its own for typing the date and time.

Both columns must hold the same kind of value, such as two moments or two dates. If they don't, the panel fails to start.

You don't need to compare the two yourself. Halogen checks that the end isn't earlier than the start.

If the columns are nullable, the user may leave the range empty or clear it. They can't save only one of the two dates.

## Labeling the range [#label]

By default, the range takes the label of its start column. You may give the whole range a better name using the :rust[`label`]:go[`Label`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-3]{meta='title="src/admin/resources/products.rs" preview="A range named Sale window, with inputs for its start and end."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-3]{meta='title="admin/products.go"'}

To rename the two inputs, use :rust[`start_label` and `end_label`]:go[`StartLabel` and `EndLabel`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-end-labels]{meta='title="src/admin/resources/products.rs" preview="A range named Sale whose inputs are named Starts and Ends."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-end-labels]{meta='title="admin/products.go"'}

You may also explain the range below its inputs using :rust[`helper_text`]:go[`HelperText`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-4]{meta='title="src/admin/resources/products.rs" preview="A range named Sale with a sentence below it about the sale price."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-4]{meta='title="admin/products.go"'}

## Requiring the range

The :rust[`required`]:go[`Required`] method asks for both ends:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-5]{meta='title="src/admin/resources/products.rs" preview="A range whose start and end are both marked as required."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-5]{meta='title="admin/products.go"'}

If the columns can't hold `null`, the range is already required.

## Picking days without times

If the hours don't matter, you may hide the times using :rust[`without_time`]:go[`WithoutTime`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-6]{meta='title="src/admin/resources/products.rs" preview="Two date inputs side by side, 11/27/2026 and 11/30/2026, without times."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-6]{meta='title="admin/products.go"'}

If the columns hold moments, Halogen saves midnight UTC of each day. Ranges over date columns never show a time.

## Hiding the seconds

You may leave out the seconds of both times using :rust[`without_seconds`]:go[`WithoutSeconds`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-7]{meta='title="src/admin/resources/products.rs" preview="A range from 12:00 AM to 11:45 PM, without seconds."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-7]{meta='title="admin/products.go"'}

If your [panel's defaults](fields.md#setting-panel-defaults) hide the seconds, :rust[`seconds`]:go[`Seconds`] shows them on this range:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-8]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-8]{meta='title="admin/products.go"'}

## Choosing a time zone [#timezone]

The range shows both times in the user's time zone. To show them on another clock, pass an IANA name to :rust[`timezone`]:go[`Timezone`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-9]{meta='title="src/admin/resources/products.rs" preview="A range from midnight on 27 November to 11:45 PM on 30 November, beside the offset GMT-5."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-9]{meta='title="admin/products.go"'}

The form still submits both moments in UTC.

## Limiting the dates

You may limit both ends using :rust[`min_date` and `max_date`]:go[`MinDate` and `MaxDate`]. The :rust[`disabled_dates`]:go[`DisabledDates`] method crosses out single days:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-limits]{meta='title="src/admin/resources/products.rs" preview="A calendar limited to November 2026, with 26 November crossed out."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-limits]{meta='title="admin/products.go"'}

The user can't start or end the range on a disabled date, or choose a range that goes over one. The server only checks the start and the end.

To require a start in the future, use the :rust[`after_date`]:go[`AfterDate`] method. The server checks it when the user saves the form:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-10]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-10]{meta='title="admin/products.go"'}

You may pass :rust[`Date::Today`]:go[`form.RelativeDateToday`] to require a day later than today. The end needs no rule of its own because it can't be earlier than the start.

## Choosing times at intervals

You may turn each time into a list using :rust[`minutes_step`]:go[`MinutesStep`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-minutes-step]{meta='title="src/admin/resources/products.rs" preview="An open list of times every 15 minutes for the start of the range."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-minutes-step]{meta='title="admin/products.go"'}

The :rust[`hours_step`]:go[`HoursStep`] and :rust[`seconds_step`]:go[`SecondsStep`] methods limit the hours and seconds. With a step for the seconds, the user types the times and the server checks them:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-11]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-11]{meta='title="admin/products.go"'}

Steps follow the same limits as those of a [date and time picker](date-time-picker.md#choosing-times-at-intervals).

## Adjusting the calendar

The weeks start on the day that is usual in your panel's [date format](../panels/languages.md#write-numbers-in-the-readers-locale), and an empty calendar opens on the current month. You may change both using :rust[`first_day_of_week` and `default_focused_date`]:go[`FirstDayOfWeek` and `DefaultFocusedDate`]:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-calendar]{meta='title="src/admin/resources/products.rs" preview="An empty range whose calendar opens on February 2027, with weeks starting on Monday."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-calendar]{meta='title="admin/products.go"'}

## Showing the range when it applies

You may show the range only when it makes sense. In this example, it appears once the product has a sale price:

::include[../../rust/examples/shop/docs/forms-fields/src/date_time_picker/date_range_picker.rs#forms/date-time-picker/date-range-picker-12]{meta='title="src/admin/resources/products.rs" preview="A Sale price of 199.00 with the date range below it."'}

::include[../../go/examples/shop/docs/forms/date-time-picker/date-range-picker/admin/products.go#forms/date-time-picker/date-range-picker-12]{meta='title="admin/products.go"'}

The :rust[`hidden_when`]:go[`HiddenWhen`] method does the opposite. Both hide the two dates together, and a hidden range submits neither of them. You may read more about [conditional fields](conditional-fields.md).

To leave the range out of the create or edit page, use :rust[`hidden_on`]:go[`HiddenOn`] as you would for [any field](fields.md#showing-a-field-on-particular-pages).

## Placing the range in the form

A range takes its place in the form's columns as a single field. It has the same :rust[`column_span`, `column_span_full`, `column_start` and `column_order`]:go[`ColumnSpan`, `ColumnSpanFull`, `ResponsiveColumnSpan`, `ColumnStart` and `ColumnOrder`] methods as [other fields](fields.md#arranging-fields-in-columns).

## Available methods

The range only has the methods in this table.

| Option | Rust | Go | Does |
|---|---|---|---|
| Range | `DateRangePicker::new` | `NewDateRangePicker` | Fill two columns from one calendar. |
| Range label | `label` | `Label` | Name the whole range. |
| End labels | `start_label`, `end_label` | `StartLabel`, `EndLabel` | Name each input. |
| Help | `helper_text` | `HelperText` | Explain the range below its inputs. |
| Required | `required` | `Required` | Ask for both ends. |
| Days alone | `without_time` | `WithoutTime` | Pick dates without times. |
| Seconds | `without_seconds`, `seconds` | `WithoutSeconds`, `Seconds` | Hide the seconds, or show them again. |
| Time zone | `timezone` | `Timezone` | Show both times on another clock. |
| Dates | `min_date`, `max_date`, `disabled_dates` | `MinDate`, `MaxDate`, `DisabledDates` | Limit the dates on offer. |
| Relative start | `after_date` | `AfterDate` | Require a start after today or now. |
| Intervals | `hours_step`, `minutes_step`, `seconds_step` | `HoursStep`, `MinutesStep`, `SecondsStep` | Accept only multiples of a step. |
| Calendar | `first_day_of_week`, `default_focused_date` | `FirstDayOfWeek`, `DefaultFocusedDate` | Choose the first weekday and opening month. |
| Conditions | `visible_when`, `hidden_when` | `VisibleWhen`, `HiddenWhen` | Follow another field's value. |
| Pages | `hidden_on` | `HiddenOn` | Leave the range out of a page. |
| Width | `column_span`, `column_span_full` | `ColumnSpan`, `ColumnSpanFull`, `ResponsiveColumnSpan` | Span more of the form's columns. |
| Position | `column_start`, `column_order` | `ColumnStart`, `ColumnOrder` | Choose the column and order. |

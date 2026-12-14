---
title: DateRangePicker
description: DateRangePicker selects two ordered dates in one calendar and writes each end to its own column.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
---

`DateRangePicker` selects two ordered dates in one calendar and writes each end to its own column.

## Usage

`form.NewDateRangePicker` takes pointers to the two fields of the model that the resource's form function receives, the start's and the end's:

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/products.go#forms/date-range-picker/1]{meta='title="admin/products.go"'}

**Binds to:** two fields that hold the same kind of moment: a `time.Time` or a `date.Date` of `go.laravel.com/date`, or a pointer to either for a nullable column.

**Compiles only on:** two `form.Moment` fields. Two kinds of moment fail the boot. The first pick sets the start and the second sets the end. The server accepts both ends or neither and requires the end at or after the start. Clearing one end clears both; a start that isn't nullable requires the range. The range is labelled from the start's column unless `Label` says otherwise.

<details>
<summary>Compiler rejection</summary>

`form.NewDateRangePicker(&p.SaleStartsAt, &p.Name)`, over a product's name, doesn't compile:

```text
string does not satisfy form.Moment (string missing in time.Time | go.laravel.com/date.Date | *time.Time | *go.laravel.com/date.Date)
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Field label](#label) | `Label` | words or an `i18n.Label` | Replace the start's label with text or a catalog's label. |
| [Supporting text](#helper_text) | `HelperText` | words or an `i18n.Label` | Associate a description below the field with its control. |
| [Required value](#required) | `Required` | — | Require both ends on Create and Edit. |
| [Calendar days](#without_time) | `WithoutTime` | — | Remove time entry. |
| [Hours and minutes](#without_seconds) | `WithoutSeconds` | — | Omit seconds from entry and write whole minutes. |
| [Visible seconds](#seconds) | `Seconds` | — | Show seconds, overriding a panel default that omits them. |
| [Display time zone](#timezone) | `Timezone` | `string` | Interpret and display instants in an IANA zone while submitting UTC. |
| [Earliest day](#min_date) | `MinDate` | `date.Date` | Reject dates before the day at either end. |
| [Latest day](#max_date) | `MaxDate` | `date.Date` | Reject dates after the day at either end. |
| [After the server clock](#after_date) | `AfterDate` | `form.RelativeDate` | Require a start later than `form.RelativeDateNow`, or on a later day than `form.RelativeDateToday`, read when the form validates. |
| [Unavailable days](#disabled_dates) | `DisabledDates` | `...date.Date` | Strike the days from the calendar and reject them on save. |
| [Hour increments](#hours_step) | `HoursStep` | `int` | Require an hour divisible by a step from 1 to 23. |
| [Minute increments](#minutes_step) | `MinutesStep` | `int` | Require a minute divisible by a step from 1 to 59. |
| [Second increments](#seconds_step) | `SecondsStep` | `int` | Show seconds and require them to be divisible by a step from 1 to 59. |
| [Starting weekday](#first_day_of_week) | `FirstDayOfWeek` | `time.Weekday` | Start the calendar's weeks on a day other than the request locale's. |
| [Empty calendar position](#default_focused_date) | `DefaultFocusedDate` | `date.Date` | Open an empty calendar on the day instead of today. |
| [Grid span](#column_span) | `ColumnSpan`, `ResponsiveColumnSpan` | `int`, or a `schema.Responsive` span | Choose a fixed or responsive number of parent-grid columns for the range. |
| [Full grid row](#column_span_full) | `ColumnSpanFull` | — | Span every column of the parent grid at every container size. |
| [Starting grid column](#column_start) | `ColumnStart` | `schema.Responsive[int]` | Choose a one-based starting column, with responsive values. |
| [Visual grid order](#column_order) | `ColumnOrder` | `schema.Responsive[int]` | Place negative orders before unordered components and positive orders after them. |
| [Excluded operation](#hidden_on) | `HiddenOn` | `...schema.Operation` | Omit the range on the Create, Edit or View operation. |
| [Visible while an expression holds](#visible_when) | `VisibleWhen` | `*form.Expression` | Evaluate the expression over live values and show the range only while it holds. |
| [Hidden while an expression holds](#hidden_when) | `HiddenWhen` | `*form.Expression` | Hide the range while the expression holds. |

The [form package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/form) lists the setters of every field, and Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation) the rules that a form's fields add.

## Labels

Labels name the control, and helper text explains the expected value.

### Field label [#label]

`Label` replaces the start's label with text, or with a catalog's label, which reads in the request's locale.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/3]{meta='title="admin/products.go"'}

[`DateRangePicker.Label` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.Label)

### Supporting text [#helper_text]

`HelperText` associates a description below the range with its control, as text or a catalog's label.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/4]{meta='title="admin/products.go"'}

[`DateRangePicker.HelperText` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.HelperText)

## Values

The create page starts empty, and the edit page loads the stored ends.

### Required value [#required]

`Required` requires both ends on Create and Edit. A start that isn't nullable already makes the range required.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/5]{meta='title="admin/products.go"'}

[`DateRangePicker.Required` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.Required)

### Calendar days [#without_time]

`WithoutTime` removes time entry. A `time.Time` column stores the picked day at midnight UTC, and a `date.Date` column the day.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/6]{meta='title="admin/products.go"'}

[`DateRangePicker.WithoutTime` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.WithoutTime)

### Hours and minutes [#without_seconds]

`WithoutSeconds` omits seconds from entry and writes whole minutes, whatever the panel's `FormDefaults` say.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/7]{meta='title="admin/products.go"'}

[`DateRangePicker.WithoutSeconds` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.WithoutSeconds)

### Visible seconds [#seconds]

`Seconds` shows seconds at both ends, even when the panel's `FormDefaults` say `WithoutSeconds`. Seconds appear by default unless the panel leaves them out.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/8]{meta='title="admin/products.go"'}

[`DateRangePicker.Seconds` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.Seconds)

### Display time zone [#timezone]

`Timezone` shows both ends in an IANA zone, and reads `MinDate` and `MaxDate` there, while the browser submits UTC. A name that isn't in the IANA database, and a zone on a column of dates alone, stop the boot.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/9]{meta='title="admin/products.go"'}

[`DateRangePicker.Timezone` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.Timezone)

## Bounds

The server checks these limits when it saves. The calendar guides the choice within the same limits.

### Earliest day [#min_date]

`MinDate` rejects dates before the day at either end. An instant's date is its date in the picker's zone, and in UTC for a range of dates alone.

[`DateRangePicker.MinDate` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.MinDate)

### Latest day [#max_date]

`MaxDate` rejects dates after the day at either end, as `MinDate` rejects dates before it.

[`DateRangePicker.MaxDate` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.MaxDate)

### After the server clock [#after_date]

`AfterDate` constrains the start against `form.RelativeDateNow` or `form.RelativeDateToday`, read when the form validates. The end keeps its comparison with the start.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/10]{meta='title="admin/products.go"'}

[`DateRangePicker.AfterDate` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.AfterDate)

### Unavailable days [#disabled_dates]

`DisabledDates` strikes the days from the calendar and rejects them at either end on save. Each call adds to the days of the earlier ones.

[`DateRangePicker.DisabledDates` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.DisabledDates)

## Steps and calendar

Set the permitted time increments and the calendar's starting position.

### Hour increments [#hours_step]

`HoursStep` requires an hour divisible by a step from 1 to 23, on whole minutes. Any other step stops the boot.

[`DateRangePicker.HoursStep` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.HoursStep)

### Minute increments [#minutes_step]

`MinutesStep` requires a minute divisible by a step from 1 to 59, on whole minutes. Any other step stops the boot. The time control lists the permitted minutes.

[`DateRangePicker.MinutesStep` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.MinutesStep)

### Second increments [#seconds_step]

`SecondsStep` shows seconds and requires them to be divisible by a step from 1 to 59. Any other step stops the boot.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/11]{meta='title="admin/products.go"'}

[`DateRangePicker.SecondsStep` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.SecondsStep)

### Starting weekday [#first_day_of_week]

`FirstDayOfWeek` starts the calendar's weeks on a `time.Weekday` instead of the day that the request's locale starts them.

[`DateRangePicker.FirstDayOfWeek` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.FirstDayOfWeek)

### Empty calendar position [#default_focused_date]

`DefaultFocusedDate` opens an empty calendar on the day instead of today. It doesn't set a value.

[`DateRangePicker.DefaultFocusedDate` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.DefaultFocusedDate)

## Place and visibility

Place the pair together, and apply visibility to both ends.

### Grid span [#column_span]

`ColumnSpan` spans a fixed number of the parent grid's columns, and `ResponsiveColumnSpan` a number for each container size.

[`DateRangePicker.ColumnSpan` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.ColumnSpan)

### Full grid row [#column_span_full]

`ColumnSpanFull` spans every column of the parent grid at every container size.

[`DateRangePicker.ColumnSpanFull` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.ColumnSpanFull)

### Starting grid column [#column_start]

`ColumnStart` sets a one-based starting column, for each container size. Set a span that leaves room for other fields.

[`DateRangePicker.ColumnStart` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.ColumnStart)

### Visual grid order [#column_order]

`ColumnOrder` places negative orders before unordered components and positive orders after them. Keyboard and screen-reader order still follow the declarations.

[`DateRangePicker.ColumnOrder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.ColumnOrder)

### Excluded operation [#hidden_on]

`HiddenOn` omits the range on the operations it takes, `schema.OperationCreate`, `schema.OperationEdit` or `schema.OperationView`. The server leaves both ends out of that operation's validation and writes.

[`DateRangePicker.HiddenOn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.HiddenOn)

### Visible while an expression holds [#visible_when]

`VisibleWhen` evaluates the [expression](../../shared/expressions.md) over live values and shows the range only while it holds. The server evaluates it again before it accepts the input.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/12]{meta='title="admin/products.go"'}

[`DateRangePicker.VisibleWhen` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.VisibleWhen)

### Hidden while an expression holds [#hidden_when]

`HiddenWhen` hides the range while the expression holds. A hidden range submits neither of its ends.

[`DateRangePicker.HiddenWhen` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.HiddenWhen)

## Testing

Submit a rejected value, then read the record again to check what was saved. An update validates the whole form, so send every field that the edit page sends. A form post from the edit page goes back to it with the errors by field, which [Laravel for Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `From` and `AssertRedirectBackWithErrors`:

::include[../../../go/examples/shop/docs/forms/date-range-picker/tests/products_test.go#forms/date-range-picker/13]{meta='title="tests/products_test.go"'}

## See also

- How-to: [Configure time zones and formatting](../panels/time-zones.md)
- Reference: [Slider](slider.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Reference: [Expressions and field-state evaluation](../../shared/expressions.md)

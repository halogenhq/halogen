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

**Compiles only on:** two `form.Moment` fields. Two kinds of moment fail the boot. The first pick sets the start and the second sets the end. The server accepts both ends or neither and requires the end at or after the start. Clearing one end clears both, and a start that isn't nullable requires the range. The range takes its label from the start's column unless `Label` says otherwise.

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
| [Field label](#label) | `Label` | Words or an `i18n.Label` | Name both ends together. |
| [End labels](#start_label) | `StartLabel`, `EndLabel` | Words or an `i18n.Label` | Name each end in place of its column. |
| [Supporting text](#helper_text) | `HelperText` | Words or an `i18n.Label` | Explain the interval. |
| [Required value](#required) | `Required` | None | Require both ends on Create and Edit. |
| [Calendar days](#without_time) | `WithoutTime` | None | Pick dates alone. |
| [Hours and minutes](#without_seconds) | `WithoutSeconds` | None | Omit seconds and write whole minutes. |
| [Visible seconds](#seconds) | `Seconds` | None | Show seconds, over a panel default that omits them. |
| [Display time zone](#timezone) | `Timezone` | `string` | Show instants in an IANA zone while submitting UTC. |
| [Earliest day](#min_date) | `MinDate` | `date.Date` | Reject dates before the day at either end. |
| [Latest day](#max_date) | `MaxDate` | `date.Date` | Reject dates after the day at either end. |
| [After the server clock](#after_date) | `AfterDate` | `form.RelativeDate` | Require a start after now or after today. |
| [Unavailable days](#disabled_dates) | `DisabledDates` | `...date.Date` | Exclude days at either end. |
| [Hour increments](#hours_step) | `HoursStep` | `int` | Require an hour divisible by a step from 1 to 23. |
| [Minute increments](#minutes_step) | `MinutesStep` | `int` | Require a minute divisible by a step from 1 to 59. |
| [Second increments](#seconds_step) | `SecondsStep` | `int` | Show seconds and require a step from 1 to 59. |
| [Starting weekday](#first_day_of_week) | `FirstDayOfWeek` | `time.Weekday` | Choose the calendar's first weekday. |
| [Empty calendar position](#default_focused_date) | `DefaultFocusedDate` | `date.Date` | Open an empty calendar on the day. |
| [Grid span](#column_span) | `ColumnSpan`, `ResponsiveColumnSpan` | `int`, or a `schema.Responsive` span | Set the range's width in the parent grid. |
| [Full grid row](#column_span_full) | `ColumnSpanFull` | None | Use the entire row. |
| [Starting grid column](#column_start) | `ColumnStart` | `schema.Responsive[int]` | Choose the first column. |
| [Visual grid order](#column_order) | `ColumnOrder` | `schema.Responsive[int]` | Adjust the visual order. |
| [Excluded operation](#hidden_on) | `HiddenOn` | `...schema.Operation` | Omit both ends on an operation. |
| [Visible while an expression holds](#visible_when) | `VisibleWhen` | `*form.Expression` | Show both ends while the expression holds. |
| [Hidden while an expression holds](#hidden_when) | `HiddenWhen` | `*form.Expression` | Hide both ends while the expression holds. |

[Field basics](field-basics.md) covers the setters that every field shares, and [Validation rules](validation-rules.md#date-comparisons) the date comparison rules. `Rules` adds any of Laravel Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Labels

The range has one label, and its two inputs take their names from their columns unless `StartLabel` and `EndLabel` name them. Each label and the supporting text take words or a [catalog's label](../../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the request's locale.

### Field label [#label]

`Label` replaces the start's label with text, or with a catalog's label.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/3]{meta='title="admin/products.go"'}

[`DateRangePicker.Label` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.Label)

### End labels [#start_label]

`StartLabel` and `EndLabel` name the range's two inputs, which otherwise take their columns' names. A catalog's label names them in the reader's language, as a dashboard's **From** and **To** read in Vietnamese.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/end-labels]{meta='title="admin/products.go"'}

[`DateRangePicker.StartLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.StartLabel)

### Supporting text [#helper_text]

`HelperText` associates a description below the range with its control, as text or a catalog's label.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/4]{meta='title="admin/products.go"'}

[`DateRangePicker.HelperText` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.HelperText)

## Values

The Create page starts empty, and the Edit page loads the stored ends.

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

Seconds show by default unless the panel's `FormDefaults` leave them out. `Seconds` shows them at both ends even then.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/8]{meta='title="admin/products.go"'}

[`DateRangePicker.Seconds` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.Seconds)

### Display time zone [#timezone]

`Timezone` shows both ends in an IANA zone, and reads `MinDate` and `MaxDate` there, while the browser submits UTC. A name that isn't in the IANA database, and a zone on columns of dates alone, stop the boot.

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

`AfterDate` requires a start later than `form.RelativeDateNow`, or on a later day than `form.RelativeDateToday`, read when the form validates. The end keeps its comparison with the start.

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

The range is one component in the form's [grid](../layouts/compose.md), and its visibility applies to both ends.

### Grid span [#column_span]

`ColumnSpan` spans a fixed number of the parent grid's columns, and `ResponsiveColumnSpan` a number for each container size.

[`DateRangePicker.ColumnSpan` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.ColumnSpan)

### Full grid row [#column_span_full]

`ColumnSpanFull` spans every column of the parent grid at every container size.

[`DateRangePicker.ColumnSpanFull` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.ColumnSpanFull)

### Starting grid column [#column_start]

`ColumnStart` sets a one-based starting column for each container size. Set a span that leaves room for other fields.

[`DateRangePicker.ColumnStart` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.ColumnStart)

### Visual grid order [#column_order]

`ColumnOrder` places negative orders before unordered components and positive orders after them. Keyboard and screen-reader order still follow the declarations.

[`DateRangePicker.ColumnOrder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.ColumnOrder)

### Excluded operation [#hidden_on]

`HiddenOn` omits the range on the operations it takes: `schema.OperationCreate`, `schema.OperationEdit` or `schema.OperationView`. The server leaves both ends out of that operation's validation and writes.

[`DateRangePicker.HiddenOn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.HiddenOn)

### Visible while an expression holds [#visible_when]

`VisibleWhen` evaluates the [expression](../../shared/schema.md#expressions) over live values and shows the range only while it holds. The server evaluates it again before it accepts the input.

::include[../../../go/examples/shop/docs/forms/date-range-picker/admin/fields.go#forms/date-range-picker/12]{meta='title="admin/products.go"'}

[`DateRangePicker.VisibleWhen` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.VisibleWhen)

### Hidden while an expression holds [#hidden_when]

`HiddenWhen` hides the range while the expression holds. A hidden range submits neither of its ends.

[`DateRangePicker.HiddenWhen` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateRangePicker.HiddenWhen)

## Testing

Submit a rejected value, then read the record again to check what was saved. An update validates the whole form, so send every field that the Edit page sends. A form post from the Edit page goes back to it with the errors by field, which [Laravel Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `From` and `AssertRedirectBackWithErrors`. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/date-range-picker/tests/products_test.go#forms/date-range-picker/13]{meta='title="tests/products_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Configure time zones and formatting](../../panels/languages.md#time-zones)
- Testing: [Test forms](../testing/forms.md)

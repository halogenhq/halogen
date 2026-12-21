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

`DateRangePicker` uses one calendar to write a start and an end to separate columns.

## Usage

`ProductResource` puts a **Runs** picker beside the sale price in a two-column **Sale** section. The user picks the first and last days, then sets each time in 15-minute steps.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_range_picker.rs#forms/date-range-picker/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form with a Sale section holding a sale price and the dates and times the sale runs between."'}

**Binds to:** a pair of `Timestamp`, `civil::DateTime` or `civil::Date` columns, including nullable variants.

**Compiles only on:** supported date columns. Mixing date kinds stops boot. The end can equal the start but can't precede it.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a date component can't show a column of type `String`
   --> src/admin/resources/products.rs:6:9
    |
  6 |         DateRangePicker::new(Product::sale_starts_at, Product::name),
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column isn't a `Timestamp`, a `Date` or a `DateTime`
    |
    = help: the trait `DateTime` is not implemented for `String`
    = note: date components take a `Timestamp`, `civil::Date` or `civil::DateTime` column, or an `Option` of one
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Field label](#label) | `label` | `impl Into<Label>` | Names both ends together. |
| [End labels](#start_label) | `start_label`, `end_label` | `impl Into<Label>` | Names each end in place of its column. |
| [Supporting text](#helper_text) | `helper_text` | `impl Into<Label>` | Explains the interval. |
| [Required value](#required) | `required` | None | Requires a complete pair. |
| [Calendar days](#without_time) | `without_time` | None | Picks dates alone. |
| [Hours and minutes](#without_seconds) | `without_seconds` | None | Omits seconds. |
| [Visible seconds](#seconds) | `seconds` | None | Shows seconds. |
| [Display time zone](#timezone) | `timezone` | `&str` | Sets the display zone. |
| [Earliest day](#min_date) | `min_date` | `civil::Date` | Bounds the earliest day. |
| [Latest day](#max_date) | `max_date` | `civil::Date` | Bounds the latest day. |
| [After the server clock](#after_date) | `after_date` | `Date` | Requires a future start. |
| [Unavailable days](#disabled_dates) | `disabled_dates` | `civil::Date`s | Excludes dates at either end. |
| [Hour increments](#hours_step) | `hours_step` | `u8` | Limits hours. |
| [Minute increments](#minutes_step) | `minutes_step` | `u8` | Limits minutes. |
| [Second increments](#seconds_step) | `seconds_step` | `u8` | Limits seconds. |
| [Starting weekday](#first_day_of_week) | `first_day_of_week` | `Weekday` | Chooses the first weekday. |
| [Empty calendar position](#default_focused_date) | `default_focused_date` | `civil::Date` | Positions the empty calendar. |
| [Grid span](#column_span) | `column_span` | a number, or a `Responsive` value | Sets the width. |
| [Full grid row](#column_span_full) | `column_span_full` | None | Uses the entire row. |
| [Starting grid column](#column_start) | `column_start` | a number, or a `Responsive` value | Chooses the first column. |
| [Visual grid order](#column_order) | `column_order` | a number, or a `Responsive` value | Adjusts visual order. |
| [Excluded operation](#hidden_on) | `hidden_on` | `Operation` | Omits both fields on one operation. |
| [Visible while an expression holds](#visible_when) | `visible_when` | `Expression` | Shows both conditionally. |
| [Hidden while an expression holds](#hidden_when) | `hidden_when` | `Expression` | Hides both conditionally. |

See [Field basics](field-basics.md) and the [date comparison rules](validation-rules.md#date-comparisons).

## Labels

The range has a shared label. Its two inputs take their names from their columns unless `start_label` and `end_label` name them. Each label and the supporting text take words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog).

### Field label [#label]

`DateRangePicker::label` replaces the start column's label. This `Form<Product>` calls the pair **Sale window**.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_range_picker.rs#forms/date-range-picker/3]{meta='preview="A Sale window range showing November 27 through November 30, 2026."'}

[`label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.label)

### End labels [#start_label]

`start_label` and `end_label` name the range's two inputs, which otherwise take their columns' names. A catalog key names them in the reader's language, as a dashboard's **From** and **To** read in Vietnamese.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_range_picker.rs#forms/date-range-picker/end-labels]{meta='title="src/admin/resources/products.rs"'}

[`start_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.start_label)

### Supporting text [#helper_text]

Put an explanation below the range with `helper_text`. This product field tells the team when the store shows the sale price.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_range_picker.rs#forms/date-range-picker/4]{meta='preview="A Sale date range from November 27 to November 30, 2026, with each end’s time and the helper text about the sale price under it."'}

[`helper_text` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.helper_text)

## Values

Clearing one end clears both. A pair of nullable columns can remain empty. A non-nullable start makes the range mandatory.

### Required value [#required]

To require both sale timestamps on Create and Edit even with nullable columns, call `required`.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_range_picker.rs#forms/date-range-picker/5]{meta='preview="A Sale starts at range with required marks on both date inputs."'}

[`required` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.required)

### Calendar days [#without_time]

`without_time` stores both product timestamps at midnight UTC on their chosen days. A civil date-time uses midnight without an offset.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_range_picker.rs#forms/date-range-picker/6]{meta='preview="A range from November 27 to November 30, 2026, with date inputs and no time controls."'}

[`without_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.without_time)

### Hours and minutes [#without_seconds]

`without_seconds` uses whole minutes for both times regardless of the panel's seconds setting.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_range_picker.rs#forms/date-range-picker/7]{meta='preview="A sale range with hours and minutes at each end and no seconds segments."'}

[`without_seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.without_seconds)

### Visible seconds [#seconds]

Use `seconds` to show seconds at both ends when the panel hides them.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_range_picker.rs#forms/date-range-picker/8]{meta='title="src/admin/resources/products.rs"'}

[`seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.seconds)

### Display time zone [#timezone]

Display the sale in the store's zone with `timezone`. Both instants still submit in UTC. Use one valid IANA zone per range. Civil columns, invalid names and repeated declarations stop boot.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_range_picker.rs#forms/date-range-picker/9]{meta='preview="A Sale starts at range shown in New York time, from November 26 at 7:00 PM to November 30 at 6:45 PM, with its GMT-5 offset."'}

[`timezone` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.timezone)

## Bounds

Fixed bounds apply to both ends. The server checks the submitted pair even if either value came from outside the calendar.

### Earliest day [#min_date]

`min_date` accepts the supplied day and later days. The latest minimum wins. An instant uses the picker zone, or UTC for date-only selection.

[`min_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.min_date)

### Latest day [#max_date]

`max_date` includes the final allowed day. The earliest maximum wins.

[`max_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.max_date)

### After the server clock [#after_date]

`after_date` checks the start. `Date::Now` compares instants when the server validates. `Date::Today` compares calendar days. The end must still equal or follow the start.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_range_picker.rs#forms/date-range-picker/10]{meta='title="src/admin/resources/products.rs"'}

[`after_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.after_date)

### Unavailable days [#disabled_dates]

`disabled_dates` prevents either endpoint from falling on a listed day. Repeat the call to add more days.

[`disabled_dates` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.disabled_dates)

## Steps and calendar

Steps apply to each end. The server checks that the corresponding component is a multiple of the step. Invalid steps stop boot.

### Hour increments [#hours_step]

`hours_step` accepts 1 to 23. Without a seconds step, hour and minute steps require whole minutes.

[`hours_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hours_step)

### Minute increments [#minutes_step]

`minutes_step` accepts 1 to 59. The opening sale form permits minutes 00, 15, 30 and 45.

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.minutes_step)

### Second increments [#seconds_step]

`seconds_step` accepts 1 to 59 and displays seconds. This variant uses 15-second intervals at both ends.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_range_picker.rs#forms/date-range-picker/11]{meta='title="src/admin/resources/products.rs"'}

[`seconds_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.seconds_step)

### Starting weekday [#first_day_of_week]

Use `first_day_of_week` with a `Weekday` to override the locale's first day.

[`first_day_of_week` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.first_day_of_week)

### Empty calendar position [#default_focused_date]

`default_focused_date` opens an empty calendar on a chosen day without preselecting a range.

[`default_focused_date` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.default_focused_date)

## Place and visibility

Treat the range as one component when arranging the [grid](../layouts/compose.md). Visibility changes affect both columns.

### Grid span [#column_span]

`column_span` sets the number of columns occupied by the pair. Pass a number or a `Responsive` value.

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_span)

### Full grid row [#column_span_full]

`column_span_full` gives the range its own row at every container width.

[`column_span_full` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_span_full)

### Starting grid column [#column_start]

`column_start` counts grid columns starting at one. Allow enough room for the span.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_start)

### Visual grid order [#column_order]

Negative `column_order` values precede unordered fields and positive ones follow. Keyboard and screen-reader order follow the declarations.

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.column_order)

### Excluded operation [#hidden_on]

`hidden_on` leaves both ends out of the specified operation, including its validation and write.

[`hidden_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hidden_on)

### Visible while an expression holds [#visible_when]

Include `Product::sale_price` in the form and pass its `filled` expression to `visible_when`. Entering a price reveals both date inputs. The server checks the same condition.

::include[../../../rust/examples/shop/docs/forms-fields/src/date_range_picker.rs#forms/date-range-picker/12]{meta='preview="Sale price $199.00 above a visible date range from November 27 to November 30, 2026."'}

[`visible_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.visible_when)

### Hidden while an expression holds [#hidden_when]

`hidden_when` hides the range when its expression holds. A hidden range submits neither endpoint.

[`hidden_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.DateRangePicker.html#method.hidden_when)

## Testing

Register the range on the product form. The [test](../testing/forms.md) sets a start 48 hours ahead and an end one hour earlier. It expects the update to return to Edit with a `sale_ends_at` error.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/date_range_picker.rs#forms/date-range-picker/13]{meta='title="tests/products.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)

---
title: TimePicker
description: TimePicker edits a time of day without a date or time-zone conversion.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: TimePicker
---

`TimePicker` edits a time of day without attaching a date or shifting time zones.

## Usage

In `OrderResource`, `Order::deliver_after` records when the customer can receive a parcel. Import `laravel::time::civil` to set delivery hours from 08:00 through 20:00 in half-hour steps.

::include[../../../rust/examples/shop/docs/forms-fields/src/time_picker.rs#forms/time-picker/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form ending in a Deliver after time picker set to 18:30."'}

**Binds to:** `civil::Time` and `Option<civil::Time>`.

**Compiles only on:** columns implementing `Time`. The browser sends `HH:MM:SS` or `HH:MM`. A cleared nullable input sends `null`.

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a time picker can't edit a column of type `jiff::timestamp::Timestamp`
   --> src/admin/resources/orders.rs:6:25
    |
  6 |         TimePicker::new(Order::placed_at),
    |         --------------- ^^^^^^^^^^^^^^^^ this column isn't a `civil::Time`
    |         |
    |         required by a bound introduced by this call
    |
    = help: the trait `Time` is not implemented for `jiff::timestamp::Timestamp`
    = note: `TimePicker` takes a `civil::Time` or `Option<civil::Time>` column; use `DateTimePicker` for `Timestamp` and `civil::Date`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | `default` | `civil::Time` | Set a fixed time. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Choose a time for each user. |
| [Hours and minutes](#without_seconds) | `without_seconds` | None | Write whole minutes. |
| [Visible seconds](#seconds) | `seconds` | None | Show seconds. |
| [Earliest time](#min_time) | `min_time` | `civil::Time` | Set the first permitted time. |
| [Latest time](#max_time) | `max_time` | `civil::Time` | Set the last permitted time. |
| [Minute increments](#minutes_step) | `minutes_step` | `u8` | Choose minute intervals. |
| [Browser-native input](#native) | `native` | None | Use the browser's input. |

See [Field basics](field-basics.md) for panel defaults and [Validation rules](validation-rules.md#date-comparisons) for messages.

## Values

Create starts with the field default. Edit shows the saved time.

### Initial value [#default]

This order field starts at 17:00. `TimePicker::default` also supplies that time when Create omits the writable field.

::include[../../../rust/examples/shop/docs/forms-fields/src/time_picker.rs#forms/time-picker/3]{meta='title="src/admin/resources/products.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.default)

### Initial value from the user [#default_with]

`default_with` takes a callback over the panel user. Return a time the column can decode. An incompatible value causes a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.default_with)

### Hours and minutes [#without_seconds]

`without_seconds` limits the delivery input to hours and minutes and writes zero seconds.

::include[../../../rust/examples/shop/docs/forms-fields/src/time_picker.rs#forms/time-picker/4]{meta='preview="A Deliver after picker holding 06:30 PM, with hour, minute and AM or PM segments and no seconds."'}

[`without_seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.without_seconds)

### Visible seconds [#seconds]

Use `seconds` on the field to override a panel that hides seconds.

::include[../../../rust/examples/shop/docs/forms-fields/src/time_picker.rs#forms/time-picker/5]{meta='preview="A Deliver after picker with hour, minute, second and AM or PM segments holding 06:30:00 PM."'}

[`seconds` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.seconds)

## Bounds

The control offers times inside the limits. The server checks them again on save.

### Earliest time [#min_time]

`min_time` allows the given time and later values. Repeating it keeps the latest minimum.

[`min_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.min_time)

### Latest time [#max_time]

`max_time` includes the last possible delivery time. The earliest maximum wins.

[`max_time` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.max_time)

### Minute increments [#minutes_step]

Use `minutes_step` to list whole-minute values divisible by the step. This order field offers quarter-hour intervals. Steps outside 1 to 59 stop boot.

::include[../../../rust/examples/shop/docs/forms-fields/src/time_picker.rs#forms/time-picker/6]{meta='title="src/admin/resources/products.rs"'}

[`minutes_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.minutes_step)

### Browser-native input [#native]

`native` uses the browser's time control. This version hides seconds. The browser receives bounds without the stepped list, and the server still enforces any steps.

::include[../../../rust/examples/shop/docs/forms-fields/src/time_picker.rs#forms/time-picker/7]{meta='preview="A native Deliver after time input holding 18:30."'}

[`native` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TimePicker.html#method.native)

## Testing

With the opening bounds on the registered order form, this [test](../testing/forms.md) submits 22:00 as staff. It expects a redirect back to Edit with a `deliver_after` error.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/time_picker.rs#forms/time-picker/8]{meta='title="tests/orders.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)

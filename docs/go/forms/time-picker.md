---
title: TimePicker
description: Set a delivery time, limit the available hours and accept only whole minutes on a schedule.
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

Use `form.NewTimePicker` for a time of day that stays the same in every time zone. Use [DateTimePicker](date-time-picker.md) for an instant.

## Usage

Shop offers delivery slots every half hour between 8 am and 8 pm.

::include[../../../go/examples/shop/docs/forms/time-picker/admin/orders.go#forms/time-picker/1]{meta='title="admin/orders.go"'}

**Binds to** a text field such as `string` or `*string`. The constructor's type constraint rules out `time.Time`. The picker writes a clock value such as `18:30:00`. A nullable field can be cleared.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.Default) | `string` | Start a create with a fixed time. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.DefaultFunc) | `func(context.Context) (string, error)` | Choose a time for the request. |
| [Hours and minutes](#without_seconds) | [`WithoutSeconds`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.WithoutSeconds) | None | Show hours and minutes. |
| [Visible seconds](#seconds) | [`Seconds`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.Seconds) | None | Show seconds in the control. |
| [Earliest time](#min_time) | [`MinTime`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.MinTime) | `string` | Set the first allowed time. |
| [Latest time](#max_time) | [`MaxTime`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.MaxTime) | `string` | Set the last allowed time. |
| [Minute increments](#minutes_step) | [`MinutesStep`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.MinutesStep) | `int` | Require a multiple of the step. |
| [Browser-native input](#native) | [`Native`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.Native) | None | Use the browser's time input. |

[Field basics](field-basics.md) covers labels, access and the panel's defaults, and [Validation rules](validation-rules.md#date-comparisons) the messages of the bounds and steps.

## Values

The panel can hide seconds in all its pickers. Override that choice on a field whose precision differs.

### Initial value [#default]

`Default` starts at 5 pm on Create, and fills a writable field that a create leaves out. Edit uses the stored time.

::include[../../../go/examples/shop/docs/forms/time-picker/admin/orders.go#forms/time-picker/3]{meta='title="admin/orders.go"'}

### Initial value from the user [#default_with]

`DefaultFunc` returns a clock value for the request, such as the start of the staff member's shift. A field with both `Default` and `DefaultFunc` stops the boot.

### Hours and minutes [#without_seconds]

`WithoutSeconds` leaves seconds out of a delivery slot's control. Use a minute step when the server must also require whole minutes.

::include[../../../go/examples/shop/docs/forms/time-picker/admin/orders.go#forms/time-picker/4]{meta='title="admin/orders.go"'}

### Visible seconds [#seconds]

Seconds show by default. `Seconds` shows them when the panel hides them and the picker has no minute step.

::include[../../../go/examples/shop/docs/forms/time-picker/admin/orders.go#forms/time-picker/5]{meta='title="admin/orders.go"'}

## Bounds

Write bounds as `HH:MM` or `HH:MM:SS`. Any other value stops the boot, such as `"25:00" isn't a time of day, such as 07:00 or 07:00:00`.

### Earliest time [#min_time]

`MinTime("08:00")` allows 8 am and refuses earlier times on save. A later call replaces the bound.

### Latest time [#max_time]

`MaxTime("20:00")` accepts 8 pm itself. A later call replaces the upper bound.

### Minute increments [#minutes_step]

A step of 15 offers four slots per hour. The server checks that the minute is divisible by 15 and the seconds are zero. A step outside 1 to 59 stops the boot with `the picker's minutes step is 60, which isn't from 1 to 59`.

::include[../../../go/examples/shop/docs/forms/time-picker/admin/orders.go#forms/time-picker/6]{meta='title="admin/orders.go"'}

### Browser-native input [#native]

With `Native`, the browser's time input receives the bounds and draws its own controls. The server still checks the delivery window and the minute step.

::include[../../../go/examples/shop/docs/forms/time-picker/admin/orders.go#forms/time-picker/7]{meta='title="admin/orders.go"'}

## Testing

Submit a time after closing, then check that a valid evening slot survives a save without a zone shift. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/time-picker/tests/orders_test.go#forms/time-picker/8]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)

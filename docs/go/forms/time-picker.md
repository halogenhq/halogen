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

**Binds to** a string field such as `string` or `*string`. The constructor's type constraint rules out `time.Time`. The picker uses a clock value such as `18:30:00`. A nullable field can be cleared.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.Default) | `string` | Start a create with a fixed value. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.DefaultFunc) | `func(context.Context) (string, error)` | Choose a value for this request. |
| [Hours and minutes](#without_seconds) | [`WithoutSeconds`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.WithoutSeconds) | none | Show hours and minutes. |
| [Visible seconds](#seconds) | [`Seconds`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.Seconds) | none | Include seconds in the control. |
| [Earliest time](#min_time) | [`MinTime`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.MinTime) | `string` | Set the first allowed time. |
| [Latest time](#max_time) | [`MaxTime`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.MaxTime) | `string` | Set the last allowed time. |
| [Minute increments](#minutes_step) | [`MinutesStep`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.MinutesStep) | `int` | Require a multiple of the step. |
| [Browser-native input](#native) | [`Native`](https://pkg.go.dev/halogenhq.dev/halogen/form#TimePicker.Native) | none | Use the browser's time input. |

See [Field basics](field-basics.md) for labels, access and placement.

## Values

The panel can hide seconds for all its pickers. Override that choice on a field when its precision differs.

### Initial value [#default]

Start at 5 pm for an omitted writable value on Create. Edit uses the stored time.

::include[../../../go/examples/shop/docs/forms/time-picker/admin/orders.go#forms/time-picker/3]{meta='title="admin/orders.go"'}

### Initial value from the user [#default_with]

Return a clock string from the request context, for example the start of the staff member's shift. Leave `Default` off when using `DefaultFunc`.

### Hours and minutes [#without_seconds]

Leave seconds out of the control for a delivery slot. Use a minute step when the server must also enforce whole minutes.

::include[../../../go/examples/shop/docs/forms/time-picker/admin/orders.go#forms/time-picker/4]{meta='title="admin/orders.go"'}

### Visible seconds [#seconds]

Seconds appear by default. `Seconds` restores them when the panel hides them and the picker has no minute step.

::include[../../../go/examples/shop/docs/forms/time-picker/admin/orders.go#forms/time-picker/5]{meta='title="admin/orders.go"'}

## Bounds

Enter bounds as `HH:MM` or `HH:MM:SS`. An invalid clock value stops registration, for example `"25:00" isn't a time of day, such as 07:00 or 07:00:00`.

### Earliest time [#min_time]

`MinTime("08:00")` allows 8 am and rejects earlier times on save. A later call replaces the bound.

### Latest time [#max_time]

`MaxTime("20:00")` accepts 8 pm itself. A later call replaces the upper bound.

### Minute increments [#minutes_step]

A step of 15 offers four slots per hour. The server checks that the minute is divisible by 15 and seconds are zero. A step outside 1 to 59 stops boot with a message such as `the picker's minutes step is 60, which isn't from 1 to 59`.

::include[../../../go/examples/shop/docs/forms/time-picker/admin/orders.go#forms/time-picker/6]{meta='title="admin/orders.go"'}

### Browser-native input [#native]

The native input receives the bounds and uses the browser's controls. The server still checks the delivery window and minute step.

::include[../../../go/examples/shop/docs/forms/time-picker/admin/orders.go#forms/time-picker/7]{meta='title="admin/orders.go"'}

## Testing

Submit a time after closing, then check that a valid evening slot survives a save without a zone shift.

::include[../../../go/examples/shop/docs/forms/time-picker/tests/orders_test.go#forms/time-picker/8]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Control who sees and changes a field](field-authorization.md)

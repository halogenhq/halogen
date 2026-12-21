---
title: OneTimeCodeInput
description: Collect a fixed number of digits, preserve leading zeros and submit a customer's code when the last box fills.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: OneTimeCodeInput
---

`form.NewOneTimeCodeInput` shows one box per digit and sends the complete code as text.

## Usage

Shop asks a member of staff to enter the code that a customer received by phone. The [record action](../../actions/index.md#write-an-action) passes the six digits to the shop's verification service.

::include[../../../go/examples/shop/docs/forms/one-time-code-input/admin/confirm_phone.go#forms/one-time-code-input/1]{meta='title="admin/confirm_phone.go"'}

Supply `Verify` when you register the action. The field checks the shape of the code. Your service checks that the code belongs to this customer, hasn't expired and hasn't been used.

**Binds to** a text field on a model or an input struct. A string keeps the zero in `012345`. Paste and autofill spread the digits across the boxes.

**Checked at boot:** a text column. A numeric `Code` field stops the boot with `the code one-time code needs a text column to keep leading zeros: use a string`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Code length](#length) | `Length` | `uint8` | Set the box count and the exact number of digits the server accepts. |
| [Submission after completion](#submit_on_completion) | `SubmitOnCompletion` | None | Submit the form when all boxes are full. |

[Field basics](field-basics.md) covers labels, requirements and placement, and [Validation rules](validation-rules.md#text-rules) gives the message of the digits rule.

## The code

The server accepts ASCII digits alone. Spaces, signs and separators fail validation. Add `Required` to reject an empty code.

### Code length [#length]

The default length is six. For an optional eight-digit code, pass `EightDigits` to the action's `Schema`.

::include[../../../go/examples/shop/docs/forms/one-time-code-input/admin/confirm_phone.go#forms/one-time-code-input/2]{meta='title="admin/confirm_phone.go"'}

A length of zero stops the boot with `the code one-time code needs at least one digit: set Length to a positive number`.

[`OneTimeCodeInput.Length` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#OneTimeCodeInput.Length)

### Submission after completion [#submit_on_completion]

Use `SubmitCode` when entering the code is the last step. Filling the last box submits the whole form. Authorization and validation still run on the server.

::include[../../../go/examples/shop/docs/forms/one-time-code-input/admin/confirm_phone.go#forms/one-time-code-input/3]{meta='title="admin/confirm_phone.go"'}

[`OneTimeCodeInput.SubmitOnCompletion` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#OneTimeCodeInput.SubmitOnCompletion)

## Testing

Use a verifier that records what it receives. The test submits three invalid codes and checks that only the complete code reaches the verifier, with its leading zero. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/one-time-code-input/admin/confirm_phone_test.go#forms/one-time-code-input/4]{meta='title="admin/confirm_phone_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)

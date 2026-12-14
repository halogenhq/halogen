---
title: OneTimeCodeInput
description: OneTimeCodeInput collects a fixed-length code with one box per digit.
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

`OneTimeCodeInput` shows a box for each digit and keeps the complete code as text.

## Usage

Derive `halogen::Input` and the serde traits on `ConfirmPhoneInput`. Its `form` function takes and returns `Form<ConfirmPhoneInput>`. The required code binds to a `String` so a leading zero survives.

::include[../../../rust/examples/shop/docs/forms-fields/src/one_time_code_input.rs#forms/one-time-code-input/1]{meta='title="src/admin/pages/confirm_phone.rs" preview="A required Code input with six empty digit boxes."'}

**Binds to:** a text column or input member.

**Compiles only on:** columns implementing `Text`. Pasting or autofilling a code distributes the digits across the boxes.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Code length](#length) | `length` | `u8` | Set the exact digit count. |
| [Submission after completion](#submit_on_completion) | `submit_on_completion` | None | Submit as the last box fills. |

[Field basics](field-basics.md) covers labels and requirements. See [Validation rules](validation-rules.md#text-rules) for the digits message.

## The code

The default is six ASCII digits. Spaces, signs and separators fail validation. Add `required` to reject an empty value too.

### Code length [#length]

`OneTimeCodeInput::length` changes both the box count and the server check. This version accepts eight digits when filled. A length of zero stops boot.

::include[../../../rust/examples/shop/docs/forms-fields/src/one_time_code_input.rs#forms/one-time-code-input/2]{meta='title="src/admin/actions/confirm_phone.rs" preview="An empty Code input of eight separate digit boxes, on a phone confirmation form."'}

[`length` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.OneTimeCodeInput.html#method.length)

### Submission after completion [#submit_on_completion]

`submit_on_completion` submits the entire form when all six boxes have digits. Authorization and the other fields' rules still apply.

::include[../../../rust/examples/shop/docs/forms-fields/src/one_time_code_input.rs#forms/one-time-code-input/3]{meta='title="src/admin/actions/confirm_phone.rs"'}

[`submit_on_completion` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.OneTimeCodeInput.html#method.submit_on_completion)

## Testing

This test builds a required code field and passes its rules to `laravel::validation::Rules`. It checks that `12345` fails and `012345` passes. See [Test forms](../testing/forms.md) for submission checks.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/one_time_code_input.rs#forms/one-time-code-input/4]{meta='title="tests/phone_codes.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)

---
title: One-Time Code
description: Ask for a code one digit at a time and submit the form when the last box fills.
type: reference
related:
  - forms/fields
  - forms/validation
  - actions/modals
api:
  rust: halogen::form::OneTimeCodeInput
  go: halogenhq.dev/halogen/form.OneTimeCodeInput
---

## Introduction

A one-time code input shows a box for each digit. Your team may type the digits or paste the whole code at once. If the browser offers to fill the code, it fills all the boxes.

Use :rust[`OneTimeCodeInput::new`]:go[`form.NewOneTimeCodeInput`]:php[`OneTimeCodeInput::make`] with a text field so a code like `047219` keeps its first zero:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/one_time_code_input.rs#forms/text-input/one-time-code-input-1]{meta='title="src/admin/actions/confirm_phone.rs" preview="A required Code field with six empty boxes."'}

::include[../../go/examples/shop/docs/forms/text-input/one-time-code-input/admin/confirm_phone.go#forms/text-input/one-time-code-input-1]{meta='title="admin/confirm_phone.go"'}

::include[../../php/examples/shop/docs/app/Forms/ConfirmPhone.php#forms/text-input/one-time-code-input-1]{meta='title="app/Admin/Actions/ConfirmPhone.php"'}

::include[../../php/examples/shop/docs/app/Forms/ConfirmPhoneInput.php#forms/text-input/one-time-code-input-1]{meta='title="app/Admin/Actions/ConfirmPhoneInput.php"'}

By default, Halogen checks that a supplied code contains exactly six digits. Use :rust[`required`]:go[`Required`]:php[`required`] to make sure the user supplies one. Your action still needs to check that the code matches the one you sent.

## Changing the number of digits

If you send eight digits, pass `8` to the :rust[`length`]:go[`Length`]:php[`length`] method. This changes both the number of boxes and the number of digits the server expects:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/one_time_code_input.rs#forms/text-input/one-time-code-input-2]{meta='title="src/admin/actions/confirm_phone.rs" preview="An empty Code input of eight separate digit boxes, on a phone confirmation form."'}

::include[../../go/examples/shop/docs/forms/text-input/one-time-code-input/admin/confirm_phone.go#forms/text-input/one-time-code-input-2]{meta='title="admin/confirm_phone.go"'}

::include[../../php/examples/shop/docs/app/Forms/Long/ConfirmPhone.php#forms/text-input/one-time-code-input-2]{meta='title="app/Admin/Actions/ConfirmPhone.php"'}

The length must be between 1 and 255. :rust[Passing zero causes a panic when you build the field.]:go[Halogen rejects a length of zero when the panel starts.]:php[Halogen rejects a length of zero when the panel starts.]

## Submitting a complete code

By default, the user submits the form after entering the code. If the code is the last thing you need, you may submit the form as soon as every box is filled using :rust[`submit_on_completion`]:go[`SubmitOnCompletion`]:php[`submitOnCompletion`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/one_time_code_input.rs#forms/text-input/one-time-code-input-3]{meta='title="src/admin/actions/confirm_phone.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/one-time-code-input/admin/confirm_phone.go#forms/text-input/one-time-code-input-3]{meta='title="admin/confirm_phone.go"'}

::include[../../php/examples/shop/docs/app/Forms/Submitting/ConfirmPhone.php#forms/text-input/one-time-code-input-3]{meta='title="app/Admin/Actions/ConfirmPhone.php"'}

## Available methods

A one-time code input also has the [methods fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Field | `OneTimeCodeInput::new` | `NewOneTimeCodeInput` | `OneTimeCodeInput::make` | Ask for six digits as text. |
| Digits | `length` | `Length` | `length` | Choose how many digits to show and check. |
| Submission | `submit_on_completion` | `SubmitOnCompletion` | `submitOnCompletion` | Submit the form when the last box fills. |

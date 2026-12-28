# One-Time Code

Ask for a code one digit at a time and submit the form when the last box fills.

## Introduction

A one-time code input shows a box for each digit. Your team may type the digits or paste the whole code at once. If the browser offers to fill in the code, it fills in all the boxes.

Pass a text field to `OneTimeCodeInput::new`, so a code like `047219` keeps its first zero:

```rs title="src/admin/actions/confirm_phone.rs" preview="A required Code field with six empty boxes."
use halogen::form::*;

#[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
pub struct ConfirmPhoneInput {
    pub code: String,
}

pub fn form(form: Form<ConfirmPhoneInput>) -> Form<ConfirmPhoneInput> {
    form.components([OneTimeCodeInput::new(ConfirmPhoneInput::code)
        .label("Code")
        .required()])
}
```

By default, a code must have exactly six digits. If you don't call `required`, your team may also leave the field empty.

Your action still needs to check that the code is the one you sent.

## Changing the number of digits

If you send eight digits, pass `8` to the `length` method. This changes the number of boxes and the number of digits that the server accepts:

```rs title="src/admin/actions/confirm_phone.rs" preview="An empty Code input of eight separate digit boxes, on a phone confirmation form."
use halogen::form::{Form, OneTimeCodeInput};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ConfirmPhoneInput {
    code: String,
}

pub fn form(form: Form<ConfirmPhoneInput>) -> Form<ConfirmPhoneInput> {
    form.components([OneTimeCodeInput::new(ConfirmPhoneInput::code).length(8)])
}
```

The length must be between 1 and 255. If you pass zero, your code panics when it builds the field.

## Submitting a complete code

By default, someone enters the code and then submits the form. If the code is the last thing you need, you may submit the form as soon as every box is filled using `submit_on_completion`:

```rs title="src/admin/actions/confirm_phone.rs"
use halogen::form::{Form, OneTimeCodeInput};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct ConfirmPhoneInput {
    code: String,
}

pub fn form(form: Form<ConfirmPhoneInput>) -> Form<ConfirmPhoneInput> {
    form.components([OneTimeCodeInput::new(ConfirmPhoneInput::code)
        .required()
        .submit_on_completion()])
}
```

## Available methods

A one-time code input also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Field | `OneTimeCodeInput::new` | Ask for six digits as text. |
| Digits | `length` | Choose how many digits to show and check. |
| Submission | `submit_on_completion` | Submit the form when the last box fills. |

---
title: OneTimeCodeInput
description: Enter a code of digits in separate boxes, with paste, autofill and optional submission on completion.
type: reference
related:
  - forms/field-basics
  - actions/modals
  - users-and-access/mfa
  - forms/text-input
prerequisites:
  - forms
filament: OneTimeCodeInput
---

`OneTimeCodeInput` collects a code as individual digit boxes while keeping its value as text.

## Usage

Use a text key in an input struct for a code that the record does not store:

```rust,standalone_crate {title="src/admin/pages/confirm_phone.rs" preview="A required Code input with six empty digit boxes."}
# use app::*;
use halogen::form::*;
#[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
pub struct ConfirmPhoneInput {
    pub code: String,
}

fn form(form: Form<ConfirmPhoneInput>) -> Form<ConfirmPhoneInput> {
    form.components((
        OneTimeCodeInput::new(ConfirmPhoneInput::code).label("Code").required(),
    ))
}
# fn main() {}
```

Pasting or autofilling fills the boxes together. A leading zero stays part of the value, so `012345` has six digits. Your application sends and checks the code; the field checks only its shape. [Ask for input in a modal](../actions/modals.md) explains using input structs in actions.

**Binds to:** `String`, `Option<String>` and `PasswordHash`, including text keys in action inputs and schema page data.

**Compiles only on:** text columns. A numeric column produces “a text field can’t edit a column of type …”.

The panel uses this field for [multi-factor authentication](../users-and-access/mfa.md).

## Options

| Method | Takes | Does |
|---|---|---|
| [`length`](#length) | `u8` | How many digits the code has, 6 unless set |
| [`submit_on_completion`](#submit_on_completion) | | Submits the form once the last digit is in |

`OneTimeCodeInput` takes the shared [field options](field-basics.md#options). It has no text-rule, trimming or default methods.

## The code



### `length`

Sets the number of boxes and the required digit count. The default is 6:

```rust,standalone_crate {title="src/admin/actions/confirm_phone.rs" preview="An empty Code input of eight separate digit boxes, on a phone confirmation form."}
# use app::*;
use halogen::form::OneTimeCodeInput;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct ConfirmPhoneInput {
    code: String,
}
# fn main() { let _ =
OneTimeCodeInput::new(ConfirmPhoneInput::code).length(8)
# ; }
```

The server rejects a nonempty value of another length or containing non-ASCII digits with "The code field must be 8 digits." Add `required()` to reject an empty value. A zero length panics while the form is built and stops boot.

[`length` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.OneTimeCodeInput.html#method.length)

### `submit_on_completion`

Submits when every box is filled. This suits a form containing only the code; users can also press its submit button.

```rust,standalone_crate {title="src/admin/actions/confirm_phone.rs"}
# use app::*;
use halogen::form::OneTimeCodeInput;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct ConfirmPhoneInput {
    code: String,
}
# fn main() { let _ =
OneTimeCodeInput::new(ConfirmPhoneInput::code).submit_on_completion()
# ; }
```

[`submit_on_completion` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.OneTimeCodeInput.html#method.submit_on_completion)

## Testing

Submit a short code and assert its field error. [Test actions](../testing/actions.md) covers modal requests; [Test forms](../testing/forms.md) covers field assertions.

```rust,no_run,test_harness {title="tests/phone_codes.rs"}
use halogen::form::{Form, OneTimeCodeInput};
use laravel::validation::Rules;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct ConfirmPhoneInput {
    code: String,
}

#[laravel::test]
async fn a_code_keeps_its_leading_zero() {
    let form = Form::<ConfirmPhoneInput>::new()
        .components((OneTimeCodeInput::new(ConfirmPhoneInput::code).required(),));
    let field = form.fields().next().expect("the code field");
    let rules = Rules::new().field(field.name(), field.rules());

    let short = [("code".into(), "12345".into())].into_iter().collect();
    let complete = [("code".into(), "012345".into())].into_iter().collect();
    assert!(rules.validate(&short).await.is_err());
    assert!(rules.validate(&complete).await.is_ok());
}
```

## See also

- How-to: [Ask for input in a modal](../actions/modals.md)
- How-to: [Multi-factor authentication](../users-and-access/mfa.md)
- Reference: [Field basics](field-basics.md)
- [`OneTimeCodeInput` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.OneTimeCodeInput.html)

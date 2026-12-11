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

`OneTimeCodeInput` collects a fixed-length code with one box per digit.

## Usage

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

**Binds to:** text columns and text input members.

**Compiles only on:** `Text` columns. Paste and autofill distribute the code across boxes. Leading zeros remain text. Add `required()` when an empty code must fail; the digit rule alone permits an empty value.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Code length](#length) | `length` | `u8` | Set the number of digit boxes and the server’s exact digit count. |
| [Submission after completion](#submit_on_completion) | `submit_on_completion` | — | Submit the containing form when every digit is entered. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## The code

The control starts with six boxes. The server accepts ASCII digits of exactly the configured count, with no spaces, signs or separators.

### Code length [#length]

Set the number of digit boxes and the server’s exact digit count. The default is six; zero stops boot.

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

[`length` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.OneTimeCodeInput.html#method.length)

### Submission after completion [#submit_on_completion]

Submit the containing form when every digit is entered. The form’s authorization and server validation still apply.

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

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)

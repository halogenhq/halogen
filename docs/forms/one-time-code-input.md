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

`OneTimeCodeInput` collects a digit code in individual boxes.

## Usage

This action checks a customer's phone-confirmation code. Your application sends the code and caches it under `customers:{id}:phone-code` before the modal opens. The action consumes the cached code on its first attempt:

```rust,standalone_crate {title="src/admin/actions/confirm_phone.rs"}
# use app::*;
use halogen::form::OneTimeCodeInput;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::cache;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::admin::resources::CustomerResource;
use crate::models::{Customer, User};

#[derive(Action)]
pub struct ConfirmPhone;

#[derive(Input, Serialize, Deserialize)]
pub struct ConfirmPhoneInput {
    pub code: String,
}

impl Action<CustomerResource> for ConfirmPhone {
    type Input = ConfirmPhoneInput;

    fn definition(
        definition: ActionDefinition<Customer, ConfirmPhoneInput>,
    ) -> ActionDefinition<Customer, ConfirmPhoneInput> {
        definition
            .icon(Icon::Smartphone)
            .schema((OneTimeCodeInput::new(ConfirmPhoneInput::code)
                .label("Code")
                .required()
                .submit_on_completion(),))
            .modal_heading("Confirm the phone number")
            .modal_description("Ask the customer for the code we texted them.")
    }

    async fn authorize(_user: &User, customer: &Customer) -> laravel::Result<Access> {
        Ok(match customer.phone {
            Some(_) => Access::allow(),
            None => Access::deny("The customer has no phone number."),
        })
    }

    async fn handle(
        customer: &mut Customer,
        _user: &User,
        input: ConfirmPhoneInput,
    ) -> laravel::Result<ActionResult> {
        let key = format!("customers:{}:phone-code", customer.id);
        let sent: Option<String> = cache::pull(&key).await?;
        if sent.as_deref() != Some(input.code.as_str()) {
            let mut errors = InvalidInput::new();
            errors.add("code", "The code doesn't match. Text the customer a new one.");
            return Err(errors.into());
        }
        Ok(ActionResult::success("Phone number confirmed."))
    }
}
# fn main() {}
```

Register it with `actions.add::<ConfirmPhone>()` in `CustomerResource::record_actions`. [Ask for input in a modal](../actions/modals.md) describes action registration and input.

Pasting or autofilling a code fills the boxes together. Values retain leading zeros, so `012345` is a six-digit code.

**Binds to:** `String`, `Option<String>` and `PasswordHash` columns, including text keys in action inputs and schema page data.

**Compiles only on:** text columns. Numeric columns fail with "a text field can't edit a column of type …".

The panel uses this field for its [multi-factor challenge](../users-and-access/mfa.md) and setup.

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
